use super::{ensure_sender, protect, restore_position, set_overlay_lock, Opening, Runtime};
use serde::{Deserialize, Serialize};
use std::sync::{atomic::Ordering, mpsc};
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_8;
use windows_core::Interface;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Streamlabs,
    Livepix,
    Viewers,
}

impl Provider {
    pub const ALL: [Self; 3] = [Self::Streamlabs, Self::Livepix, Self::Viewers];

    pub(crate) fn index(self) -> usize {
        match self {
            Self::Streamlabs => 0,
            Self::Livepix => 1,
            Self::Viewers => 2,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Streamlabs => "alerts-streamlabs",
            Self::Livepix => "alerts-livepix",
            Self::Viewers => "stream-viewers",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Streamlabs => "Alertas do Streamlabs",
            Self::Livepix => "Alertas do LivePix",
            Self::Viewers => "Espectadores",
        }
    }

    pub(crate) fn parse_url(self, value: &str) -> Option<Url> {
        let url = Url::parse(value.trim()).ok()?;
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
                    "streamlabs.com" | "www.streamlabs.com" => {
                        url.path().strip_prefix("/widgets/")?
                    }
                    "widgets.streamlabs.com" => url.path().strip_prefix('/')?,
                    _ => return None,
                };
                let (widget, suffix) = path
                    .trim_end_matches('/')
                    .split_once('/')
                    .unwrap_or((path.trim_end_matches('/'), ""));
                let matches_widget = match provider {
                    Self::Viewers => {
                        matches!(widget, "viewer-count" | "viewer-counter" | "viewercount")
                    }
                    _ => widget == "alert-box",
                };
                if !matches_widget {
                    return None;
                }
                let valid_id = |id: &str| {
                    !id.is_empty()
                        && id != "v1"
                        && id
                            .bytes()
                            .all(|byte| byte.is_ascii_alphanumeric() || b"_-.~".contains(&byte))
                };
                let id = suffix.strip_prefix("v1/").unwrap_or(suffix);
                if !(valid_id(id)
                    || (id.is_empty()
                        && url
                            .query_pairs()
                            .any(|(name, value)| name == "token" && valid_id(&value))))
                {
                    return None;
                }
            }
            _ => return None,
        }
        Some(url)
    }

    fn invalid_link(self) -> &'static str {
        match self {
            Self::Streamlabs => "Copie a URL do widget Alert Box no painel do Streamlabs.",
            Self::Livepix => "Cole o link de incorporação do widget de alertas do LivePix.",
            Self::Viewers => "Copie a URL do widget Contador de espectadores no Streamlabs.",
        }
    }

    fn unlocked_default_position(self, overlay: &WebviewWindow) -> Option<(i32, i32)> {
        let monitor = overlay.primary_monitor().ok()??;
        let area = monitor.work_area();
        let size = overlay.outer_size().ok()?;
        let free = area.size.width.saturating_sub(size.width);
        let dx = match self {
            Self::Streamlabs => 28.min(free),
            Self::Livepix => free / 2,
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

pub fn statuses(app: &AppHandle, settings: &super::Settings) -> [Status; 3] {
    let runtime = app.state::<Runtime>();
    Provider::ALL.map(|provider| Status {
        saved: settings.alerts[provider.index()].secret.is_some(),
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
        Provider::Livepix => return Err("O link do LivePix vem do painel do seu widget.".into()),
    };
    open::that_detached(dashboard).map_err(|_| "Não consegui abrir o painel do Streamlabs.".into())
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

fn show_position_guide(overlay: &WebviewWindow, locked: bool) {
    let javascript = if locked {
        "document.getElementById('chat-live-alert-guide')?.remove();"
    } else {
        r#"
        if (document.body && !document.getElementById('chat-live-alert-guide')) {
            const guide = document.createElement('div');
            guide.id = 'chat-live-alert-guide';
            guide.textContent = 'Arraste pela barra e trave a posição no Enquadraê';
            guide.style.cssText = 'all:initial;position:fixed;left:10px;right:10px;bottom:10px;z-index:2147483647;pointer-events:none;padding:7px 10px;border-radius:6px;border:1px dashed #d4c0ff;background:#171423dc;color:#f3edff;text-align:center;font:12px Segoe UI,sans-serif';
            document.body.append(guide);
        }
        "#
    };
    let _ = overlay.eval(javascript);
}

fn mute_webview(overlay: &WebviewWindow) -> Result<(), String> {
    let (sender, receiver) = mpsc::sync_channel(1);
    overlay
        .with_webview(move |view| {
            // The browser starts on about:blank. Mute the native audio channel before navigation.
            let muted = unsafe {
                view.controller()
                    .CoreWebView2()
                    .and_then(|core| core.cast::<ICoreWebView2_8>())
                    .and_then(|core| core.SetIsMuted(true))
            }
            .is_ok();
            let _ = sender.send(muted);
        })
        .map_err(|_| "Não consegui configurar o áudio dos alertas.")?;
    match receiver.recv_timeout(std::time::Duration::from_secs(5)) {
        Ok(true) => Ok(()),
        _ => Err("Não consegui silenciar o widget. A janela não foi aberta.".into()),
    }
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
    let (position, url) = {
        let settings = runtime.settings.lock().expect("settings lock");
        let config = &settings.alerts[index];
        let url = if input.trim().is_empty() {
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
    runtime.alert_locked[index].store(false, Ordering::Relaxed);
    let blank = Url::parse("about:blank").expect("about:blank URL");
    let overlay = WebviewWindowBuilder::new(app, provider.label(), WebviewUrl::External(blank))
        .title(format!("{} • Arraste para mover", provider.title()))
        .inner_size(410.0, if matches!(provider, Provider::Viewers) { 100.0 } else { 245.0 })
        .visible(false).focused(false).always_on_top(true).skip_taskbar(true)
        .transparent(true).shadow(false).resizable(false)
        .background_color(tauri::window::Color(0, 0, 0, 0))
        .on_navigation(move |target| target.as_str() == "about:blank" || provider.parse_url(target.as_str()).is_some())
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_page_load(move |overlay, payload| {
            if payload.event() != PageLoadEvent::Finished || provider.parse_url(payload.url().as_str()).is_none() { return; }
            let _ = overlay.eval("document.documentElement.style.setProperty('background','transparent','important');document.body?.style.setProperty('background','transparent','important');");
            let runtime = overlay.app_handle().state::<Runtime>();
            show_position_guide(&overlay, runtime.alert_locked[index].load(Ordering::Relaxed));
        })
        .build().map_err(|_| "Não consegui criar a janela de alertas.")?;
    if let Err(error) = mute_webview(&overlay) {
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
    super::save_widget_url(app, Some(provider), &url)?;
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
pub fn close_alert(window: WebviewWindow, provider: Provider) -> Result<(), String> {
    ensure_sender(&window)?;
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
