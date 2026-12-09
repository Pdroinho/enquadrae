use super::{ensure_sender, protect, restore_position, set_overlay_lock, Opening, Runtime};
use serde::{Deserialize, Serialize};
use std::sync::{atomic::Ordering, mpsc};
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
#[cfg(windows)]
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
#[cfg(windows)]
use windows_core::Interface;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Streamlabs,
    Livepix,
    Viewers,
    Twitch,
}

impl Provider {
    pub const ALL: [Self; 4] = [Self::Streamlabs, Self::Livepix, Self::Viewers, Self::Twitch];

    pub(crate) fn index(self) -> usize {
        match self {
            Self::Streamlabs => 0,
            Self::Livepix => 1,
            Self::Viewers => 2,
            Self::Twitch => 3,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Streamlabs => "alerts-streamlabs",
            Self::Livepix => "alerts-livepix",
            Self::Viewers => "stream-viewers",
            Self::Twitch => "alerts-twitch",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Streamlabs => "Alertas do Streamlabs",
            Self::Livepix => "Alertas do LivePix",
            Self::Viewers => "Espectadores",
            Self::Twitch => "Alertas da Twitch",
        }
    }

    pub(crate) fn parse_url(self, value: &str) -> Option<Url> {
        let url = Url::parse(value.trim()).ok()?;
        if matches!(self, Self::Twitch) {
            return self.allows_navigation(&url).then_some(url);
        }
        if url.scheme() != "https"
            || url.port().is_some()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            return None;
        }
        match (self, url.host_str()?) {
            (Self::Livepix, "widget.livepix.gg") => {
                let id = url.path().strip_prefix("/embed/")?.trim_end_matches('/');
                if id.len() != 36 || uuid::Uuid::parse_str(id).is_err() {
                    return None;
                }
            }
            (provider @ (Self::Streamlabs | Self::Viewers), host) => {
                let path = match host {
                    // Streamlabs serves the same widget under /widgets/... and at the root,
                    // e.g. /alert-box/v3/TOKEN, which is the current Alert Box link.
                    "streamlabs.com" | "www.streamlabs.com" => {
                        let path = url.path().strip_prefix('/')?;
                        path.strip_prefix("widgets/").unwrap_or(path)
                    }
                    "widgets.streamlabs.com" => url.path().strip_prefix('/')?,
                    _ => return None,
                };
                let path = path.trim_end_matches('/');
                let (widget, suffix) = path.split_once('/').unwrap_or((path, ""));
                let matches_widget = match provider {
                    Self::Viewers => {
                        matches!(widget, "viewer-count" | "viewer-counter" | "viewercount")
                    }
                    _ => matches!(widget, "alert-box" | "alertbox"),
                };
                if !matches_widget {
                    return None;
                }
                if super::streamlabs_token(&url).is_none()
                    || suffix.contains('/') && !is_version_path(suffix)
                {
                    return None;
                }
            }
            _ => return None,
        }
        Some(url)
    }

    /// Hosts this widget may redirect between while it loads.
    pub(crate) fn allows_navigation(self, url: &Url) -> bool {
        let local = url.scheme() == "http"
            && url.host_str() == Some("127.0.0.1")
            && url.port() == Some(super::LOCAL_PORT);
        if matches!(self, Self::Twitch) {
            return local && matches!(url.path(), "/alerts" | "/twitch-alerts");
        }
        if matches!(self, Self::Viewers) && local && url.path() == "/viewers" {
            return true;
        }
        url.scheme() == "https"
            && match (self, url.host_str()) {
                (Self::Livepix, Some(host)) => {
                    host == "livepix.gg" || host.ends_with(".livepix.gg")
                }
                (_, Some(host)) => host == "streamlabs.com" || host.ends_with(".streamlabs.com"),
                _ => false,
            }
    }

    fn allows_local(self, url: &Url) -> bool {
        url.scheme() == "http" && url.host_str() == Some("127.0.0.1")
    }

    fn invalid_link(self) -> &'static str {
        match self {
            Self::Streamlabs => "Copie a URL do widget Alert Box no painel do Streamlabs.",
            Self::Livepix => "Cole o link de incorporação do widget de alertas do LivePix.",
            Self::Viewers => "Entre com a Twitch ou cole o link do Contador de espectadores do Streamlabs.",
            Self::Twitch => "Entre com a Twitch ou informe o canal na aba Chat.",
        }
    }

    fn unlocked_default_position(self, overlay: &WebviewWindow) -> Option<(i32, i32)> {
        let monitor = overlay.primary_monitor().ok()??;
        let area = monitor.work_area();
        let size = overlay.outer_size().ok()?;
        let free = area.size.width.saturating_sub(size.width);
        let dx = match self {
            Self::Streamlabs => 28.min(free),
            Self::Livepix | Self::Twitch => free / 2,
            Self::Viewers => free.saturating_sub(28),
        };
        let y = if matches!(self, Self::Viewers) {
            area.size.height.saturating_sub(size.height + 28)
        } else {
            56
        };
        Some((area.position.x + dx as i32, area.position.y + y as i32))
    }
}

/// Without a Streamlabs counter, a Twitch account gets the app's own viewer counter.
pub(crate) fn own_viewers(settings: &super::Settings) -> bool {
    settings.alerts[Provider::Viewers.index()].secret.is_none() && settings.twitch_account.is_some()
}

pub(crate) fn own_viewers_url() -> String {
    format!("http://127.0.0.1:{}/viewers", super::LOCAL_PORT)
}

fn is_version_path(suffix: &str) -> bool {
    suffix
        .split_once('/')
        .is_some_and(|(version, id)| version.starts_with('v') && !id.contains('/'))
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
pub struct AlertSettings {
    pub(super) secret: Option<Vec<u8>>,
    pub(super) position: Option<(i32, i32)>,
}

#[derive(Clone, Serialize)]
pub struct Status {
    saved: bool,
    opened: bool,
    locked: bool,
}

pub fn statuses(app: &AppHandle, settings: &super::Settings) -> [Status; 4] {
    let runtime = app.state::<Runtime>();
    Provider::ALL.map(|provider| Status {
        saved: match provider {
            Provider::Twitch => settings.twitch.is_some(),
            Provider::Viewers => settings.alerts[provider.index()].secret.is_some() || own_viewers(settings),
            _ => settings.alerts[provider.index()].secret.is_some(),
        },
        opened: app.get_webview_window(provider.label()).is_some(),
        locked: app.get_webview_window(provider.label()).is_some()
            && runtime.alert_locked[provider.index()].load(Ordering::Relaxed),
    })
}

#[tauri::command]
pub fn alert_dashboard(window: WebviewWindow, provider: Provider) -> Result<(), String> {
    ensure_sender(&window)?;
    let dashboard = match provider {
        Provider::Streamlabs => "https://streamlabs.com/dashboard#/alertbox",
        Provider::Viewers => "https://streamlabs.com/dashboard#/widgets/viewercount",
        Provider::Livepix => "https://dashboard.livepix.gg/widgets",
        Provider::Twitch => "https://dashboard.twitch.tv/",
    };
    open::that_detached(dashboard).map_err(|_| "Não consegui abrir o navegador.".into())
}

#[tauri::command]
pub async fn alert_clipboard(window: WebviewWindow, provider: Provider) -> Result<String, String> {
    ensure_sender(&window)?;
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.get_text())
        .ok()
        .and_then(|text| provider.parse_url(&text))
        .map(Into::into)
        .ok_or_else(|| provider.invalid_link().into())
}

pub fn show_position_guide(overlay: &WebviewWindow, locked: bool) {
    let javascript = if locked {
        "document.getElementById('chat-live-alert-guide')?.remove();".to_owned()
    } else {
        let name = if overlay.label() == super::OVERLAY { "Chat" } else { "Alertas" };
        format!(
            r#"
        if (document.body && !document.getElementById('chat-live-alert-guide')) {{
            const guide = document.createElement('div');
            guide.id = 'chat-live-alert-guide';
            guide.style.cssText = 'all:initial;position:fixed;inset:0;z-index:2147483647;pointer-events:none;box-sizing:border-box;border:2px dashed #cdb6ff;background:#cdb6ff12;font:600 12px Segoe UI,sans-serif;color:#1a1324';
            const tag = (text, css) => {{ const el = document.createElement('div'); el.textContent = text; el.style.cssText = 'all:initial;position:absolute;padding:4px 9px;border-radius:6px;background:#cdb6ff;color:#1a1324;font:700 12px Segoe UI,sans-serif;' + css; guide.append(el); }};
            tag('{name}', 'left:8px;top:8px');
            tag('Arraste pela barra de cima para mover', 'left:50%;top:50%;transform:translate(-50%,-50%);background:#171423e6;color:#f3edff;font-weight:600;white-space:nowrap');
            tag('Ctrl + Shift + F9 trava', 'right:8px;bottom:8px;background:#171423e6;color:#f3edff');
            document.body.append(guide);
        }}
        "#
        )
    };
    let _ = overlay.eval(&javascript);
}

pub fn mute_webview(overlay: &WebviewWindow, mute: bool) -> Result<(), String> {
    let (sender, receiver) = mpsc::sync_channel(1);
    overlay
        .with_webview(move |view| {
            // The browser starts on about:blank. Mute the native audio channel before navigation.
            #[cfg(windows)]
            let muted = unsafe {
                view.controller()
                    .CoreWebView2()
                    .and_then(|core| core.cast::<ICoreWebView2_8>())
                    .and_then(|core| core.SetIsMuted(mute))
            }
            .is_ok();
            #[cfg(target_os = "linux")]
            let muted = {
                use webkit2gtk::WebViewExt;
                view.inner().set_is_muted(mute);
                true
            };
            #[cfg(not(any(windows, target_os = "linux")))]
            let muted = { let _ = (&view, mute); true };
            let _ = sender.send(muted);
        })
        .map_err(|_| "Não consegui configurar o áudio dos alertas.")?;
    match receiver.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(true) => Ok(()),
        _ => Err("Não consegui silenciar o widget. A janela não foi aberta.".into()),
    }
}

fn plays_sound(app: &tauri::AppHandle, provider: Provider) -> bool {
    matches!(provider, Provider::Twitch | Provider::Livepix)
        && app.state::<Runtime>().settings.lock().expect("settings lock").prefs.screen_sound
}

/// One switch for every sound the overlays on screen make. OBS sources are not affected.
#[tauri::command]
pub async fn set_screen_sound(window: WebviewWindow, on: bool) -> Result<super::Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        settings.prefs.screen_sound = on;
        super::persist(app, &settings)?;
    }
    for provider in [Provider::Twitch, Provider::Livepix] {
        if let Some(overlay) = app.get_webview_window(provider.label()) {
            let _ = mute_webview(&overlay, !on);
        }
    }
    super::publish(app);
    Ok(super::snapshot(app))
}

#[tauri::command]
pub async fn show_alert(
    window: WebviewWindow,
    provider: Provider,
    input: String,
) -> Result<super::Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    let runtime = app.state::<Runtime>();
    let index = provider.index();
    if runtime.alert_opening[index].swap(true, Ordering::Acquire) {
        return Err("Essa janela de alertas já está abrindo.".into());
    }
    let _opening = Opening(&runtime.alert_opening[index]);
    let own = matches!(provider, Provider::Viewers) && input.trim() == "enquadrae";
    let (position, url) = {
        let mut settings = runtime.settings.lock().expect("settings lock");
        if own {
            if settings.twitch_account.is_none() {
                return Err("Entre com a Twitch para usar o contador do Enquadraê.".into());
            }
            settings.alerts[index].secret = None;
            super::persist(app, &settings)?;
        }
        let config = &settings.alerts[index];
        let url = if matches!(provider, Provider::Twitch) {
            if !runtime.local_pages.load(Ordering::Relaxed) {
                return Err(format!(
                    "A porta local {} está ocupada. Reinicie o Enquadraê.",
                    super::LOCAL_PORT
                ));
            }
            settings
                .twitch
                .as_deref()
                .map(super::twitch_alerts_url)
                .and_then(|url| Url::parse(&url).ok())
        } else if matches!(provider, Provider::Viewers) && (own || input.trim().is_empty() && own_viewers(&settings)) {
            Url::parse(&own_viewers_url()).ok()
        } else if input.trim().is_empty() {
            config
                .secret
                .as_deref()
                .and_then(|bytes| protect(bytes, false))
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .and_then(|url| provider.parse_url(&url))
        } else {
            provider.parse_url(&input)
        };
        (config.position, url.ok_or(provider.invalid_link())?)
    };
    let previous_position = if let Some(overlay) = app.get_webview_window(provider.label()) {
        let current = overlay.outer_position().ok().map(|p| (p.x, p.y));
        overlay
            .destroy()
            .map_err(|_| "Não consegui fechar a janela anterior.")?;
        current.or(position)
    } else {
        position
    };
    // A destroyed window keeps its label for a moment; wait so the new one can take it.
    for _ in 0..40 {
        if app.get_webview_window(provider.label()).is_none() { break; }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    runtime.alert_locked[index].store(false, Ordering::Relaxed);
    let blank = Url::parse("about:blank").expect("about:blank URL");
    let overlay = WebviewWindowBuilder::new(app, provider.label(), WebviewUrl::External(blank))
        .title(format!("{} • Arraste para mover", provider.title()))
        .inner_size(
            if matches!(provider, Provider::Livepix) { 420.0 } else { 410.0 },
            match provider { Provider::Viewers => 100.0, Provider::Livepix => 315.0, _ => 245.0 },
        )
        .visible(false).focused(false).always_on_top(true).skip_taskbar(true)
        .transparent(true).shadow(false).resizable(false).maximizable(false).minimizable(false)
        .background_color(tauri::window::Color(0, 0, 0, 0))
        .additional_browser_args(super::BROWSER_ARGS)
        .on_navigation(move |target| target.as_str() == "about:blank" || provider.allows_navigation(target))
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_page_load(move |overlay, payload| {
            if payload.event() != PageLoadEvent::Finished || !provider.allows_navigation(payload.url()) { return; }
            let _ = overlay.eval("document.documentElement.style.setProperty('background','transparent','important');document.body?.style.setProperty('background','transparent','important');");
            // LivePix lays its alert out for an 800 × 600 source: shrink it to fit the window.
            if matches!(provider, Provider::Livepix) {
                let _ = overlay.eval("(()=>{const fit=()=>document.documentElement.style.zoom=String(innerWidth/800);fit();addEventListener('resize',fit);})()");
            }
            let runtime = overlay.app_handle().state::<Runtime>();
            show_position_guide(&overlay, runtime.alert_locked[index].load(Ordering::Relaxed));
        })
        .build().map_err(|_| "Não consegui criar a janela de alertas.")?;
    // The app's own alerts and LivePix follow the "sound on my screen" switch;
    // the other widgets always stay muted.
    if let Err(error) = mute_webview(&overlay, !plays_sound(app, provider)) {
        let _ = overlay.close();
        return Err(error);
    }
    restore_position(
        &overlay,
        previous_position.or_else(|| provider.unlocked_default_position(&overlay)),
    );
    if overlay.navigate(url.clone()).is_err() || overlay.show().is_err() {
        let _ = overlay.close();
        return Err("Não consegui abrir o widget de alertas.".into());
    }
    if !matches!(provider, Provider::Twitch) && !provider.allows_local(&url) {
        super::save_widget_url(app, Some(provider), &url)?;
    }
    super::remember_session(app, Some(provider), Some(false));
    super::publish(app);
    Ok(super::snapshot(app))
}

#[tauri::command]
pub fn alert_lock(window: WebviewWindow, provider: Provider) -> Result<(), String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    let overlay = app
        .get_webview_window(provider.label())
        .ok_or("Abra o widget de alertas primeiro.")?;
    let runtime = app.state::<Runtime>();
    let locked = !runtime.alert_locked[provider.index()].load(Ordering::Relaxed);
    set_overlay_lock(&overlay, locked)?;
    runtime.alert_locked[provider.index()].store(locked, Ordering::Relaxed);
    show_position_guide(&overlay, locked);
    super::remember_position(app, &overlay, Some(provider));
    super::publish(app);
    Ok(())
}

#[tauri::command]
pub fn alert_test(
    window: WebviewWindow,
    provider: Provider,
    kind: Option<String>,
) -> Result<(), String> {
    ensure_sender(&window)?;
    let overlay = window
        .app_handle()
        .get_webview_window(provider.label())
        .ok_or("Abra a janela de alertas primeiro.")?;
    overlay
        .eval(&format!(
            "window.enquadraeTest?.({})",
            kind.filter(|kind| {
                matches!(
                    kind.as_str(),
                    "follow" | "sub" | "gift" | "bits" | "raid" | "points"
                )
            })
            .map(|kind| format!("'{kind}'"))
            .unwrap_or_default()
        ))
        .map_err(|_| "Não consegui mostrar o alerta de teste.".into())
}

#[tauri::command]
pub fn close_alert(window: WebviewWindow, provider: Provider) -> Result<(), String> {
    ensure_sender(&window)?;
    super::remember_session(window.app_handle(), Some(provider), None);
    if let Some(overlay) = window.app_handle().get_webview_window(provider.label()) {
        overlay
            .close()
            .map_err(|_| "Não consegui fechar o widget de alertas.")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_the_alert_provider_and_path() {
        let labs = Provider::Streamlabs;
        let pix = Provider::Livepix;
        let viewers = Provider::Viewers;
        assert!(viewers
            .parse_url("https://streamlabs.com/widgets/viewer-count?token=demo")
            .is_some());
        assert!(viewers
            .parse_url("https://widgets.streamlabs.com/viewer-count/v1/demo")
            .is_some());
        assert!(viewers
            .parse_url("https://streamlabs.com/widgets/alert-box/v1/demo")
            .is_none());
        assert!(labs
            .parse_url("https://streamlabs.com/widgets/alert-box/v1/demo?theme=1")
            .is_some());
        assert!(labs
            .parse_url("https://widgets.streamlabs.com/alert-box/v1/demo")
            .is_some());
        assert!(labs
            .parse_url("https://streamlabs.com/alert-box/v3/ABC123")
            .is_some());
        assert!(labs
            .parse_url("https://streamlabs.com/alert-box/v3/ABC123/extra")
            .is_none());
        assert!(labs
            .parse_url("https://streamlabs.com/widgets/chat-box/v1/demo")
            .is_none());
        assert!(labs
            .parse_url("https://widgets.streamlabs.com.invalid/alert-box/v1/demo")
            .is_none());
        assert!(pix
            .parse_url("https://widget.livepix.gg/embed/00000000-0000-4000-8000-000000000001")
            .is_some());
        assert!(pix
            .parse_url("https://widget.livepix.gg/embed/invalid")
            .is_none());
        assert!(pix
            .parse_url("https://widget.livepix.gg/embed/00000000000040008000000000000001")
            .is_none());
        assert!(pix
            .parse_url("https://livepix.gg/embed/00000000-0000-4000-8000-000000000001")
            .is_none());
    }
}
