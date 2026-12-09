#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alerts;
mod bridge;
mod mcp;
mod connect;
mod look;
mod notify;
mod update;

use serde::{Deserialize, Serialize};
#[cfg(windows)]
use std::ptr;
use std::{
    fs,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};
use tauri::{
    webview::NewWindowResponse, AppHandle, Emitter, LogicalSize, Manager, Url, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};
#[cfg(windows)]
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB},
};

const DASHBOARD: &str = "https://streamlabs.com/dashboard#/widgets/chat-box";
const HOTKEY: &str = "Ctrl+Shift+F9";
const OVERLAY: &str = "chat-overlay";
const WIDGET_STYLE: &str = include_str!("../ui/widget-presentation.js");
/// Every WebView2 in the app shares one environment, so all windows must pass the same
/// arguments. The defaults keep Tauri's flags and let alert media play without a click.
pub(crate) const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection --autoplay-policy=no-user-gesture-required";
const LOCAL_PORT: u16 = 47_895;

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
struct Preferences {
    width: u32,
    height: u32,
    opacity: u32,
    position: Option<(i32, i32)>,
    inactivity: u32,
    arrivals: bool,
    screen_sound: bool,
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            width: 350,
            height: 310,
            opacity: 100,
            position: None,
            inactivity: 25,
            arrivals: true,
            screen_sound: false,
        }
    }
}

impl Preferences {
    fn normalize(&mut self) {
        self.width = self.width.clamp(280, 580);
        self.height = self.height.clamp(190, 560);
        self.opacity = self.opacity.clamp(40, 100);
        if self.inactivity != 0 {
            self.inactivity = self.inactivity.clamp(10, 120);
        }
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(default)]
struct Settings {
    prefs: Preferences,
    secret: Option<Vec<u8>>,
    alerts: Vec<alerts::AlertSettings>,
    twitch: Option<String>,
    source: ChatSource,
    twitch_account: Option<connect::TwitchAccount>,
    twitch_client_id: Option<String>,
    look: look::Look,
    obs: ObsSettings,
    session: Session,
    notify: notify::NotifySettings,
    ai: bridge::AiSettings,
}

/// What was on screen when the app last ran: `Some(locked)` for each open overlay.
/// The next start puts everything back exactly so.
#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
struct Session {
    chat: Option<bool>,
    alerts: [Option<bool>; 4],
}

pub(crate) fn remember_session(app: &AppHandle, provider: Option<alerts::Provider>, value: Option<bool>) {
    let runtime = app.state::<Runtime>();
    let mut settings = runtime.settings.lock().expect("settings lock");
    let slot = match provider {
        Some(provider) => &mut settings.session.alerts[provider.index()],
        None => &mut settings.session.chat,
    };
    if *slot != value {
        *slot = value;
        let _ = persist(app, &settings);
    }
}

/// Fade the page out, swap the frame while it is invisible, then fade back in.
const FADE_OUT: &str = "window.__enqFade?.cancel();window.__enqFade=document.documentElement.animate([{filter:'opacity(1)'},{filter:'opacity(0)'}],{duration:130,easing:'ease-in',fill:'forwards'});";
const FADE_IN: &str = "window.__enqFade?.cancel();window.__enqFade=document.documentElement.animate([{filter:'opacity(0)'},{filter:'opacity(1)'}],{duration:220,easing:'ease-out'});";

fn apply_lock(app: &AppHandle, overlay: &WebviewWindow, provider: Option<alerts::Provider>, locked: bool) {
    let runtime = app.state::<Runtime>();
    if set_overlay_lock(overlay, locked).is_err() {
        return;
    }
    match provider {
        Some(provider) => {
            runtime.alert_locked[provider.index()].store(locked, Ordering::Relaxed);
            remember_position(app, overlay, Some(provider));
        }
        None => runtime.locked.store(locked, Ordering::Relaxed),
    }
    alerts::show_position_guide(overlay, locked);
    remember_session(app, provider, Some(locked));
}

fn show_panel(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.unminimize();
        let _ = main.show();
        set_panel_awake(&main, true);
        let _ = main.set_focus();
    }
}

/// A hidden window keeps its WebView2 drawing and running timers. Telling the
/// controller it is invisible lets the browser suspend the panel while it sits in the tray.
fn set_panel_awake(window: &WebviewWindow, awake: bool) {
    #[cfg(windows)]
    let _ = window.with_webview(move |view| unsafe {
        let _ = view.controller().SetIsVisible(awake);
    });
    #[cfg(not(windows))]
    let _ = (window, awake);
}

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
    use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    let open = MenuItem::with_id(app, "open", "Abrir o Enquadraê", true, None::<&str>)?;
    let lock = MenuItem::with_id(app, "lock", "Travar ou ajustar a tela (Ctrl+Shift+F9)", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &lock, &PredefinedMenuItem::separator(app)?, &quit])?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("Enquadraê")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => show_panel(app),
            "lock" => {
                let _ = toggle_all(app);
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                show_panel(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

fn restore_session(app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        let session = app.state::<Runtime>().settings.lock().expect("settings lock").session.clone();
        let Some(main) = app.get_webview_window("main") else { return };
        if let Some(locked) = session.chat {
            if show_chat(main.clone(), String::new(), false).await.is_ok() {
                if locked {
                    if let Some(overlay) = app.get_webview_window(OVERLAY) {
                        apply_lock(&app, &overlay, None, true);
                    }
                }
            } else {
                remember_session(&app, None, None);
            }
        }
        for provider in alerts::Provider::ALL {
            let Some(locked) = session.alerts[provider.index()] else { continue };
            if alerts::show_alert(main.clone(), provider, String::new()).await.is_ok() {
                if locked {
                    if let Some(overlay) = app.get_webview_window(provider.label()) {
                        apply_lock(&app, &overlay, Some(provider), true);
                    }
                }
            } else {
                remember_session(&app, Some(provider), None);
            }
        }
        publish(&app);
    });
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
struct ObsSettings {
    port: u16,
    password: Option<Vec<u8>>,
}

impl Default for ObsSettings {
    fn default() -> Self {
        Self {
            port: 4455,
            password: None,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum ChatSource {
    #[default]
    Streamlabs,
    Twitch,
}

fn twitch_channel(value: &str) -> Option<String> {
    let value = value.trim();
    let value = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))
        .map(|rest| rest.trim_start_matches("www.").trim_start_matches("m."))
        .and_then(|rest| rest.strip_prefix("twitch.tv/"))
        .map(|rest| rest.split(['/', '?', '#']).next().unwrap_or_default())
        .unwrap_or(value)
        .trim_start_matches(['#', '@'])
        .to_ascii_lowercase();
    (2..=25)
        .contains(&value.len())
        .then_some(value)
        .filter(|name| {
            name.bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
}

pub(crate) fn twitch_url() -> String {
    format!("http://127.0.0.1:{LOCAL_PORT}/chat")
}

pub(crate) fn twitch_alerts_url(_channel: &str) -> String {
    format!("http://127.0.0.1:{LOCAL_PORT}/alerts")
}

/// Streamlabs uses one widget token per account for every widget. The token in any
/// widget link fills the other Streamlabs links that are still empty.
pub(crate) fn streamlabs_token(url: &Url) -> Option<String> {
    let host = url.host_str()?;
    if host != "streamlabs.com" && !host.ends_with(".streamlabs.com") {
        return None;
    }
    let valid = |id: &str| {
        !id.is_empty()
            && id
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_-.~".contains(&byte))
    };
    let mut segments: Vec<&str> = url
        .path_segments()?
        .filter(|part| !part.is_empty())
        .collect();
    if segments.first() == Some(&"widgets") {
        segments.remove(0);
    }
    if segments.is_empty() {
        return None;
    }
    segments.remove(0);
    if segments.first().is_some_and(|part| {
        part.len() > 1 && part.starts_with('v') && part[1..].bytes().all(|b| b.is_ascii_digit())
    }) {
        segments.remove(0);
    }
    match segments.as_slice() {
        [id] if valid(id) => Some((*id).to_owned()),
        [] => url
            .query_pairs()
            .find(|(name, value)| name == "token" && valid(value))
            .map(|(_, value)| value.into_owned()),
        _ => None,
    }
}

fn fill_streamlabs_links(settings: &mut Settings, token: &str) {
    let derived = [
        (
            None,
            format!("https://streamlabs.com/widgets/chat-box/v1/{token}"),
        ),
        (
            Some(alerts::Provider::Streamlabs),
            format!("https://streamlabs.com/alert-box/v3/{token}"),
        ),
        (
            Some(alerts::Provider::Viewers),
            format!("https://streamlabs.com/widgets/viewer-count?token={token}"),
        ),
    ];
    for (provider, link) in derived {
        let slot = match provider {
            Some(provider) => &mut settings.alerts[provider.index()].secret,
            None => &mut settings.secret,
        };
        if slot.is_none() {
            *slot = protect(link.as_bytes(), true);
        }
    }
}

#[derive(Default)]
struct Runtime {
    settings: Mutex<Settings>,
    locked: AtomicBool,
    hotkey: AtomicBool,
    opening: AtomicBool,
    alert_opening: [AtomicBool; 4],
    alert_locked: [AtomicBool; 4],
    local_pages: AtomicBool,
    inbox: notify::SharedInbox,
    bridge: bridge::Bridge,
    pending_moves: Mutex<[Option<tauri::async_runtime::JoinHandle<()>>; 5]>,
}

#[derive(Clone, Serialize)]
struct Snapshot {
    prefs: Preferences,
    saved: bool,
    opened: bool,
    locked: bool,
    shortcut: bool,
    alerts: [alerts::Status; 4],
    source: ChatSource,
    twitch: Option<String>,
    twitch_login: Option<String>,
    twitch_client: bool,
    look: look::Look,
    media: std::collections::BTreeMap<String, String>,
    obs_port: u16,
    local_base: String,
    notify_enabled: bool,
    ai_enabled: bool,
    ai_ready: bool,
    viewers_own: bool,
    ai_clients: Vec<String>,
    ai_seen: Vec<String>,
}

fn config(app: &AppHandle) -> Result<PathBuf, String> {
    app.path()
        .app_local_data_dir()
        .map(|path| path.join("settings.json"))
        .map_err(|err| err.to_string())
}

fn persist(app: &AppHandle, settings: &Settings) -> Result<(), String> {
    let path = config(app)?;
    let parent = path.parent().ok_or("Pasta de configuração inválida")?;
    fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    let staging = path.with_extension("tmp");
    let bytes = serde_json::to_vec(settings).map_err(|err| err.to_string())?;
    fs::write(&staging, bytes).map_err(|err| err.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&staging, fs::Permissions::from_mode(0o600));
    }
    fs::rename(staging, path).map_err(|err| err.to_string())
}

/// Outside Windows there is no DPAPI: the settings file lives in the user's private
/// app folder (mode 0600 on Linux), so the bytes are stored as they are.
#[cfg(not(windows))]
fn protect(bytes: &[u8], _encrypt: bool) -> Option<Vec<u8>> {
    Some(bytes.to_vec())
}

#[cfg(windows)]
fn protect(bytes: &[u8], encrypt: bool) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into().ok()?,
        pbData: bytes.as_ptr().cast_mut(),
    };
    let mut result = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: ptr::null_mut(),
    };
    // DPAPI binds the stored widget link to the current Windows user.
    unsafe {
        let ok = if encrypt {
            CryptProtectData(
                &input,
                ptr::null(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                1,
                &mut result,
            )
        } else {
            CryptUnprotectData(
                &input,
                ptr::null_mut(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                1,
                &mut result,
            )
        };
        if ok == 0 || result.pbData.is_null() {
            return None;
        }
        let output = std::slice::from_raw_parts(result.pbData, result.cbData as usize).to_vec();
        LocalFree(result.pbData.cast());
        Some(output)
    }
}

fn widget_url(value: &str) -> Option<Url> {
    let url = Url::parse(value.trim()).ok()?;
    if url.scheme() != "https"
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let path = match url.host_str()? {
        "streamlabs.com" | "www.streamlabs.com" => url.path().strip_prefix("/widgets/chat-box/")?,
        "widgets.streamlabs.com" => url.path().strip_prefix("/chat-box/")?,
        _ => return None,
    };
    let token = path
        .strip_prefix("v1/")
        .unwrap_or(path)
        .trim_end_matches('/');
    if token.is_empty()
        || !token
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"_-.~".contains(&byte))
    {
        return None;
    }
    Some(url)
}

fn save_widget_url(
    app: &AppHandle,
    provider: Option<alerts::Provider>,
    url: &Url,
) -> Result<(), String> {
    let runtime = app.state::<Runtime>();
    let mut settings = runtime.settings.lock().expect("settings lock");
    let want = url.as_str().as_bytes();
    let slot = match provider {
        Some(provider) => &settings.alerts[provider.index()].secret,
        None => &settings.secret,
    };
    if slot
        .as_deref()
        .and_then(|secret| protect(secret, false))
        .as_deref()
        == Some(want)
    {
        return Ok(());
    }
    let encrypted = protect(want, true).ok_or("O Windows não conseguiu proteger o link.")?;
    let backup = (
        settings.secret.clone(),
        settings
            .alerts
            .iter()
            .map(|a| a.secret.clone())
            .collect::<Vec<_>>(),
    );
    match provider {
        Some(provider) => settings.alerts[provider.index()].secret = Some(encrypted),
        None => settings.secret = Some(encrypted),
    }
    if let Some(token) = streamlabs_token(url) {
        fill_streamlabs_links(&mut settings, &token);
    }
    if let Err(error) = persist(app, &settings) {
        settings.secret = backup.0;
        for (alert, secret) in settings.alerts.iter_mut().zip(backup.1) {
            alert.secret = secret;
        }
        return Err(format!("Não consegui salvar o link neste PC. {error}"));
    }
    Ok(())
}

#[tauri::command]
fn save_link(
    window: WebviewWindow,
    provider: Option<alerts::Provider>,
    input: String,
) -> Result<bool, String> {
    ensure_sender(&window)?;
    let url = match provider {
        Some(provider) => provider.parse_url(&input),
        None => widget_url(&input),
    };
    if let Some(url) = url {
        save_widget_url(window.app_handle(), provider, &url)?;
        Ok(true)
    } else {
        Ok(false)
    }
}

fn ensure_sender(window: &WebviewWindow) -> Result<(), String> {
    if window.label() == "main" {
        Ok(())
    } else {
        Err("Origem inválida".into())
    }
}

fn snapshot(app: &AppHandle) -> Snapshot {
    let runtime = app.state::<Runtime>();
    let mut settings = runtime.settings.lock().expect("settings lock");
    let (look_light, media) = look::light(&mut settings.look);
    Snapshot {
        prefs: settings.prefs.clone(),
        saved: settings.secret.is_some(),
        opened: app.get_webview_window(OVERLAY).is_some(),
        locked: runtime.locked.load(Ordering::Relaxed),
        shortcut: runtime.hotkey.load(Ordering::Relaxed),
        alerts: alerts::statuses(app, &settings),
        source: settings.source,
        twitch: settings.twitch.clone(),
        twitch_login: settings
            .twitch_account
            .as_ref()
            .map(|account| account.login.clone()),
        twitch_client: settings.twitch_client_id.is_some()
            || option_env!("ENQUADRAE_TWITCH_CLIENT_ID").is_some(),
        look: look_light,
        media,
        obs_port: settings.obs.port,
        local_base: format!("http://127.0.0.1:{LOCAL_PORT}"),
        notify_enabled: settings.notify.enabled,
        ai_enabled: settings.ai.enabled,
        ai_ready: settings
            .twitch_account
            .as_ref()
            .is_some_and(|account| account.extended),
        viewers_own: alerts::own_viewers(&settings),
        ai_clients: settings.ai.clients.clone(),
        ai_seen: bridge::seen(app),
    }
}

fn publish(app: &AppHandle) {
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit("overlay-state", snapshot(app));
    }
}

#[tauri::command]
fn read_state(window: WebviewWindow) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    Ok(snapshot(window.app_handle()))
}

#[tauri::command]
fn dashboard(window: WebviewWindow) -> Result<(), String> {
    ensure_sender(&window)?;
    open::that_detached(DASHBOARD).map_err(|_| "Não consegui abrir o navegador.".into())
}

#[tauri::command]
async fn clipboard_link(window: WebviewWindow) -> Result<String, String> {
    ensure_sender(&window)?;
    let text = arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.get_text())
        .map_err(|_| "Copie o link do Chat Box no Streamlabs e tente de novo.".to_string())?;
    widget_url(&text)
        .map(Into::into)
        .ok_or_else(|| "Esse conteúdo não é um link do widget Chat Box.".into())
}

fn appearance(window: &WebviewWindow, opacity: u32) -> Result<(), String> {
    window
        .eval(format!(
            "document.documentElement.style.opacity = {};",
            f64::from(opacity) / 100.0
        ))
        .map_err(|_| "Não consegui ajustar a opacidade.".into())
}

fn restore_position(window: &WebviewWindow, position: Option<(i32, i32)>) {
    let Ok(size) = window.outer_size() else {
        return;
    };
    let default_position = window.primary_monitor().ok().flatten().map(|monitor| {
        let area = monitor.work_area();
        let x = area.position.x + area.size.width.saturating_sub(size.width + 28) as i32;
        (x, area.position.y + 56)
    });
    let Some((x, y)) = position.or(default_position) else {
        return;
    };
    let Ok(monitors) = window.available_monitors() else {
        return;
    };
    // A window dragged to the very top or edge sits a little off the work area (title bar,
    // invisible borders), so use the nearest monitor and keep a margin instead of giving up.
    let distance = |monitor: &tauri::Monitor| {
        let area = monitor.work_area();
        let (left, top) = (area.position.x, area.position.y);
        let right = left.saturating_add(area.size.width as i32);
        let bottom = top.saturating_add(area.size.height as i32);
        let dx = (left - x).max(0).max(x - right);
        let dy = (top - y).max(0).max(y - bottom);
        i64::from(dx) * i64::from(dx) + i64::from(dy) * i64::from(dy)
    };
    if let Some(monitor) = monitors.iter().min_by_key(|monitor| distance(monitor)) {
        const SLACK: i32 = 48;
        let area = monitor.work_area();
        let min_x = area.position.x - SLACK;
        let min_y = area.position.y - SLACK;
        let max_x = (area.position.x + area.size.width.saturating_sub(size.width) as i32 + SLACK).max(min_x);
        let max_y = (area.position.y + area.size.height.saturating_sub(size.height) as i32 + SLACK).max(min_y);
        let (x, y) = (x.clamp(min_x, max_x), y.clamp(min_y, max_y));
        let _ = window.set_position(tauri::PhysicalPosition::new(x, y));
        // Saved positions are the content's corner: move the frame so the content lands there.
        if let (Ok(outer), Ok(inner)) = (window.outer_position(), window.inner_position()) {
            let (dx, dy) = (inner.x - outer.x, inner.y - outer.y);
            if dx != 0 || dy != 0 {
                let _ = window.set_position(tauri::PhysicalPosition::new(x - dx, y - dy));
            }
        }
    }
}

struct Opening<'a>(&'a AtomicBool);
impl Drop for Opening<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

#[tauri::command]
async fn show_chat(window: WebviewWindow, input: String, demo: bool) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    let runtime = app.state::<Runtime>();
    if runtime.opening.swap(true, Ordering::Acquire) {
        return Err("A sobreposição já está abrindo.".into());
    }
    let _opening = Opening(&runtime.opening);
    let (prefs, url) = {
        let settings = runtime.settings.lock().expect("settings lock");
        let url = if demo {
            None
        } else if settings.source == ChatSource::Twitch {
            if !runtime.local_pages.load(Ordering::Relaxed) {
                return Err(format!("A porta local {LOCAL_PORT} está ocupada. Feche outro Enquadraê aberto e reinicie o app."));
            }
            let channel = settings
                .twitch
                .as_deref()
                .ok_or("Informe o canal da Twitch para abrir o chat.")?;
            {
                let _ = channel;
                Some(Url::parse(&twitch_url()).map_err(|_| "Canal inválido.")?)
            }
        } else if input.trim().is_empty() {
            let stored = settings
                .secret
                .as_deref()
                .and_then(|bytes| protect(bytes, false))
                .and_then(|bytes| String::from_utf8(bytes).ok())
                .and_then(|text| widget_url(&text));
            Some(stored.ok_or("Cole o link do Chat Box para abrir o chat.")?)
        } else {
            Some(
                widget_url(&input)
                    .ok_or("Use a URL do widget Chat Box, copiada no painel do Streamlabs.")?,
            )
        };
        (settings.prefs.clone(), url)
    };

    let url_arg = url
        .clone()
        .map(WebviewUrl::External)
        .unwrap_or_else(|| WebviewUrl::App("demo.html".into()));
    if let Some(previous) = app.get_webview_window(OVERLAY) {
        remember_position(app, &previous, None);
        previous
            .destroy()
            .map_err(|_| "Não consegui fechar a sobreposição anterior.")?;
    }
    // A destroyed window keeps its label for a moment; wait so the new one can take it.
    for _ in 0..40 {
        if app.get_webview_window(OVERLAY).is_none() { break; }
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
    runtime.locked.store(false, Ordering::Relaxed);
    let title = if demo {
        "Exemplo • Arraste para mover"
    } else {
        "Chat • Arraste para mover"
    };
    let starting_opacity = f64::from(prefs.opacity) / 100.0;
    let on_load_script = format!(
        "document.documentElement.style.opacity = {}; if (['streamlabs.com','www.streamlabs.com','widgets.streamlabs.com'].includes(location.hostname)) {{ document.documentElement.style.setProperty('background-color','transparent','important'); if (document.body) document.body.style.setProperty('background-color','transparent','important'); }}",
        starting_opacity
    );
    let remote = url.is_some();
    let local_twitch = url
        .as_ref()
        .is_some_and(|url| url.host_str() == Some("127.0.0.1"));
    let presentation = WIDGET_STYLE
        .replace("CHAT_BEHAVIOR", &behavior_json(&prefs))
        .replace(
            "PLATFORM_LOGOS",
            &serde_json::json!({
                "twitch": include_str!("../ui/assets/twitch.svg"),
                "youtube": include_str!("../ui/assets/youtube.svg"),
                "kick": include_str!("../ui/assets/kick.svg"),
                "facebook": include_str!("../ui/assets/facebook.svg"),
                "x": include_str!("../ui/assets/x.svg"),
            })
            .to_string(),
        );
    let overlay = WebviewWindowBuilder::new(app, OVERLAY, url_arg)
        .title(title)
        .inner_size(prefs.width as f64, prefs.height as f64)
        .visible(false)
        .focused(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .background_color(tauri::window::Color(0, 0, 0, 0))
        .additional_browser_args(BROWSER_ARGS)
        .on_navigation(move |target| {
            if local_twitch {
                target.host_str() == Some("127.0.0.1") && target.port() == Some(LOCAL_PORT)
            } else if remote {
                widget_url(target.as_str()).is_some()
            } else {
                target.host_str() == Some("tauri.localhost")
            }
        })
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_page_load(move |window, payload| {
            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                let _ = window.eval(&on_load_script);
                if remote && !local_twitch {
                    let _ = window.eval(&presentation);
                }
                let locked = window.app_handle().state::<Runtime>().locked.load(Ordering::Relaxed);
                alerts::show_position_guide(&window, locked);
            }
        })
        .build()
        .map_err(|_| "Não consegui criar a sobreposição.")?;
    restore_position(&overlay, prefs.position);
    overlay
        .show()
        .map_err(|_| "Não consegui exibir a sobreposição.")?;
    if let Some(url) = url.filter(|_| !local_twitch) {
        save_widget_url(app, None, &url)?;
    }
    if !demo {
        remember_session(app, None, Some(false));
    }
    publish(app);
    Ok(snapshot(app))
}

fn remember_position(app: &AppHandle, overlay: &WebviewWindow, provider: Option<alerts::Provider>) {
    // The content's corner: it stays put when locking hides the title bar.
    if let Ok(position) = overlay.inner_position() {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        let slot = match provider {
            Some(provider) => &mut settings.alerts[provider.index()].position,
            None => &mut settings.prefs.position,
        };
        let current = Some((position.x, position.y));
        if *slot == current {
            return;
        }
        let previous = std::mem::replace(slot, current);
        if persist(app, &settings).is_err() {
            match provider {
                Some(provider) => settings.alerts[provider.index()].position = previous,
                None => settings.prefs.position = previous,
            }
        }
    }
}

fn schedule_position_save(app: &AppHandle, label: &str, provider: Option<alerts::Provider>) {
    let runtime = app.state::<Runtime>();
    let index = provider.map_or(0, |value| value.index() + 1);
    let mut moves = runtime.pending_moves.lock().expect("pending moves lock");
    if let Some(previous) = moves[index].take() {
        previous.abort();
    }
    let handle = app.clone();
    let label = label.to_owned();
    moves[index] = Some(tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        let app = handle.clone();
        let _ = handle.run_on_main_thread(move || {
            if let Some(overlay) = app.get_webview_window(&label) {
                remember_position(&app, &overlay, provider);
            }
        });
    }));
}

#[tauri::command]
fn close_chat(window: WebviewWindow) -> Result<(), String> {
    ensure_sender(&window)?;
    remember_session(window.app_handle(), None, None);
    if let Some(overlay) = window.app_handle().get_webview_window(OVERLAY) {
        overlay
            .close()
            .map_err(|_| "Não consegui fechar a sobreposição.")?;
    }
    Ok(())
}

#[cfg(not(windows))]
fn suppress_window_outline(_overlay: &WebviewWindow, _locked: bool) {}

/// Games and apps that set themselves "always on top" (or grab the foreground) can end up
/// above the overlays. Windows lets the latest topmost window win, so reclaim the top
/// whenever the foreground window changes, and every couple of seconds just in case.
#[cfg(windows)]
fn keep_on_top(app: AppHandle) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetForegroundWindow, IsWindowVisible, SetWindowPos, HWND_TOPMOST, SWP_ASYNCWINDOWPOS,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE,
    };
    std::thread::spawn(move || {
        let mut last_foreground = 0isize;
        let mut ticks = 0u32;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(250));
            ticks = ticks.wrapping_add(1);
            let foreground = unsafe { GetForegroundWindow() } as isize;
            if foreground == last_foreground && ticks % 8 != 0 {
                continue;
            }
            last_foreground = foreground;
            let labels = std::iter::once(OVERLAY).chain(alerts::Provider::ALL.iter().map(|p| p.label()));
            for label in labels {
                let Some(window) = app.get_webview_window(label) else { continue };
                let Ok(hwnd) = window.hwnd() else { continue };
                let hwnd = hwnd.0.cast();
                if hwnd as isize == foreground || unsafe { IsWindowVisible(hwnd) } == 0 {
                    continue;
                }
                unsafe {
                    SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER | SWP_ASYNCWINDOWPOS,
                    );
                }
            }
        }
    });
}

#[cfg(windows)]
fn suppress_window_outline(overlay: &WebviewWindow, locked: bool) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT,
        DWMWCP_DONOTROUND,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    };

    let Ok(hwnd) = overlay.hwnd() else {
        return;
    };
    let hwnd = hwnd.0.cast();
    // Tao keeps WS_CAPTION on undecorated windows and hides it through WM_NCCALCSIZE.
    // Changing the style bits or disabling DWM non-client rendering makes Windows paint
    // the classic frame, so only the Windows 11 accent border and rounded corners change.
    let border: u32 = if locked { 0xffff_fffe } else { 0xffff_ffff };
    let corner = if locked {
        DWMWCP_DONOTROUND
    } else {
        DWMWCP_DEFAULT
    } as u32;
    for (attribute, value) in [
        (DWMWA_WINDOW_CORNER_PREFERENCE, corner),
        (DWMWA_BORDER_COLOR, border),
    ] {
        // Older Windows versions may not implement the border and corner attributes.
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                attribute as u32,
                (&value as *const u32).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }
    }
    unsafe {
        SetWindowPos(
            hwnd,
            ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
        );
    }
}

fn set_overlay_lock(overlay: &WebviewWindow, locked: bool) -> Result<(), String> {
    // Keep the content exactly where and as big as it was: only the frame comes and goes.
    let content = overlay.inner_position().ok().zip(overlay.inner_size().ok());
    overlay
        .set_decorations(!locked)
        .map_err(|_| "Não consegui mudar a barra da sobreposição.")?;
    if let Some((position, size)) = content {
        let _ = overlay.set_size(size);
        if let (Ok(outer), Ok(inner)) = (overlay.outer_position(), overlay.inner_position()) {
            let _ = overlay.set_position(tauri::PhysicalPosition::new(
                position.x - (inner.x - outer.x),
                position.y - (inner.y - outer.y),
            ));
        }
    }
    if overlay.set_ignore_cursor_events(locked).is_err() {
        let _ = overlay.set_decorations(locked);
        return Err("Não consegui mudar o modo de cliques.".into());
    }
    suppress_window_outline(overlay, locked);
    Ok(())
}

fn toggle(app: &AppHandle) -> Result<(), String> {
    let overlay = app
        .get_webview_window(OVERLAY)
        .ok_or("Abra o chat ou o exemplo primeiro.")?;
    let runtime = app.state::<Runtime>();
    let locked = !runtime.locked.load(Ordering::Relaxed);
    set_overlay_lock(&overlay, locked)?;
    runtime.locked.store(locked, Ordering::Relaxed);
    publish(app);
    Ok(())
}

/// One switch for every overlay: if anything on screen can still be moved, lock it all;
/// otherwise unlock it all so it can be arranged.
fn toggle_all(app: &AppHandle) -> Result<(), String> {
    let runtime = app.state::<Runtime>();
    let chat = app.get_webview_window(OVERLAY);
    let alerts: Vec<_> = alerts::Provider::ALL
        .into_iter()
        .filter_map(|provider| app.get_webview_window(provider.label()).map(|window| (provider, window)))
        .collect();
    if chat.is_none() && alerts.is_empty() {
        return Err("Abra o chat ou os alertas primeiro.".into());
    }
    let any_unlocked = (chat.is_some() && !runtime.locked.load(Ordering::Relaxed))
        || alerts
            .iter()
            .any(|(provider, _)| !runtime.alert_locked[provider.index()].load(Ordering::Relaxed));
    let locked = any_unlocked;
    let mut windows: Vec<(Option<alerts::Provider>, WebviewWindow)> = alerts
        .into_iter()
        .map(|(provider, window)| (Some(provider), window))
        .collect();
    windows.extend(chat.map(|window| (None, window)));
    let app = app.clone();
    std::thread::spawn(move || {
        for (_, overlay) in &windows {
            let _ = overlay.eval(FADE_OUT);
        }
        std::thread::sleep(std::time::Duration::from_millis(140));
        for (provider, overlay) in &windows {
            apply_lock(&app, overlay, *provider, locked);
        }
        publish(&app);
        std::thread::sleep(std::time::Duration::from_millis(90));
        for (_, overlay) in &windows {
            let _ = overlay.eval(FADE_IN);
        }
    });
    Ok(())
}

#[tauri::command]
fn lock_all(window: WebviewWindow) -> Result<(), String> {
    ensure_sender(&window)?;
    toggle_all(window.app_handle())
}

#[tauri::command]
fn toggle_lock(window: WebviewWindow) -> Result<(), String> {
    ensure_sender(&window)?;
    toggle(window.app_handle())
}

#[tauri::command]
fn adjust(window: WebviewWindow, width: u32, height: u32, opacity: u32) -> Result<(), String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    let runtime = app.state::<Runtime>();
    let mut settings = runtime.settings.lock().expect("settings lock");
    let mut next = Preferences {
        width,
        height,
        opacity,
        ..settings.prefs.clone()
    };
    next.normalize();
    if let Some(overlay) = app.get_webview_window(OVERLAY) {
        overlay
            .set_size(LogicalSize::new(next.width, next.height))
            .map_err(|_| "Não consegui redimensionar a sobreposição.")?;
        appearance(&overlay, next.opacity)?;
    }
    settings.prefs = next;
    persist(app, &settings)
}

fn behavior_json(prefs: &Preferences) -> String {
    serde_json::json!({"inactivity":prefs.inactivity,"arrivals":prefs.arrivals}).to_string()
}

#[tauri::command]
fn chat_behavior(window: WebviewWindow, inactivity: u32, arrivals: bool) -> Result<(), String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    let runtime = app.state::<Runtime>();
    let mut settings = runtime.settings.lock().expect("settings lock");
    settings.prefs.inactivity = inactivity;
    settings.prefs.arrivals = arrivals;
    settings.prefs.normalize();
    persist(app, &settings)?;
    if let Some(overlay) = app.get_webview_window(OVERLAY) {
        let _ = overlay.eval(format!(
            "document.dispatchEvent(new CustomEvent('chat-live-behavior', {{detail:{}}}));",
            behavior_json(&settings.prefs)
        ));
    }
    Ok(())
}

fn source_url(app: &AppHandle, provider: Option<alerts::Provider>) -> Result<String, String> {
    let runtime = app.state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    if matches!(provider, Some(alerts::Provider::Twitch))
        || (provider.is_none() && settings.source == ChatSource::Twitch)
    {
        let channel = settings
            .twitch
            .as_deref()
            .ok_or("Entre com a Twitch antes de usar esta fonte.")?;
        return Ok(if provider.is_some() {
            twitch_alerts_url(channel)
        } else {
            twitch_url()
        });
    }
    if matches!(provider, Some(alerts::Provider::Viewers)) && alerts::own_viewers(&settings) {
        return Ok(alerts::own_viewers_url());
    }
    let encrypted = match provider {
        Some(provider) => settings.alerts[provider.index()].secret.as_deref(),
        None => settings.secret.as_deref(),
    };
    encrypted
        .and_then(|bytes| protect(bytes, false))
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|value| match provider {
            Some(provider) => provider.parse_url(&value),
            None => widget_url(&value),
        })
        .map(|url| url.to_string())
        .ok_or_else(|| "Conecte o Streamlabs ou cole o link do widget antes.".into())
}

#[tauri::command]
fn copy_obs_source(
    window: WebviewWindow,
    provider: Option<alerts::Provider>,
) -> Result<(), String> {
    ensure_sender(&window)?;
    let url = source_url(window.app_handle(), provider)?;
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(url))
        .map_err(|_| "Não consegui copiar a URL para a área de transferência.".into())
}

/// URL for a source the panel creates in OBS through obs-websocket.
#[tauri::command]
fn obs_source_url(
    window: WebviewWindow,
    provider: Option<alerts::Provider>,
) -> Result<String, String> {
    ensure_sender(&window)?;
    source_url(window.app_handle(), provider)
}

#[derive(Serialize)]
struct ObsConnection {
    port: u16,
    password: String,
}

/// The obs-websocket password goes to the panel only, which talks to OBS directly.
#[tauri::command]
fn obs_settings(window: WebviewWindow) -> Result<ObsConnection, String> {
    ensure_sender(&window)?;
    let runtime = window.app_handle().state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    Ok(ObsConnection {
        port: settings.obs.port,
        password: settings
            .obs
            .password
            .as_deref()
            .and_then(|bytes| protect(bytes, false))
            .and_then(|bytes| String::from_utf8(bytes).ok())
            .unwrap_or_default(),
    })
}

#[tauri::command]
fn save_obs_settings(window: WebviewWindow, port: u16, password: String) -> Result<(), String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    let runtime = app.state::<Runtime>();
    let mut settings = runtime.settings.lock().expect("settings lock");
    settings.obs.port = if port == 0 { 4455 } else { port };
    settings.obs.password = if password.is_empty() {
        None
    } else {
        Some(
            protect(password.as_bytes(), true)
                .ok_or("O Windows não conseguiu proteger a senha.")?,
        )
    };
    persist(app, &settings)
}

#[tauri::command]
fn chat_source(
    window: WebviewWindow,
    source: ChatSource,
    channel: Option<String>,
) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        if let Some(channel) = channel.filter(|value| !value.trim().is_empty()) {
            settings.twitch = Some(
                twitch_channel(&channel)
                    .ok_or("Use o nome do canal da Twitch, por exemplo pdroinho.")?,
            );
        }
        settings.source = source;
        persist(app, &settings)?;
    }
    publish(app);
    Ok(snapshot(app))
}

#[tauri::command]
fn creator_link(window: WebviewWindow, platform: &str) -> Result<(), String> {
    ensure_sender(&window)?;
    let url = match platform {
        "x" => "https://x.com/Pdroinho",
        "twitch" => "https://www.twitch.tv/Pdroinho",
        _ => return Err("Rede inválida.".into()),
    };
    open::that_detached(url).map_err(|_| "Não consegui abrir o perfil no navegador.".into())
}

fn main() {
    // Started by an AI client (Claude, Codex): speak MCP on stdio, no window.
    if std::env::args().any(|arg| arg == "--mcp") {
        mcp::run();
        return;
    }
    tauri::Builder::default()
        // Opening the app again while it sits in the tray just brings the panel back.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| show_panel(app)))
        .manage(Runtime::default())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            #[cfg(windows)]
            keep_on_top(app.handle().clone());
            let runtime = app.state::<Runtime>();
            if let Some(mut saved) = config(app.handle())
                .ok()
                .and_then(|path| fs::read(path).ok())
                .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            {
                saved.prefs.normalize();
                saved.look.normalize();
                *runtime.settings.lock().expect("settings lock") = saved;
            }
            {
                let mut settings = runtime.settings.lock().expect("settings lock");
                settings
                    .alerts
                    .resize_with(alerts::Provider::ALL.len(), Default::default);
                // Fill Streamlabs links saved before the account token was shared.
                let token = std::iter::once(&settings.secret)
                    .chain(settings.alerts.iter().map(|alert| &alert.secret))
                    .filter_map(|secret| secret.as_deref().and_then(|bytes| protect(bytes, false)))
                    .filter_map(|bytes| String::from_utf8(bytes).ok())
                    .filter_map(|text| Url::parse(&text).ok())
                    .find_map(|url| streamlabs_token(&url));
                if let Some(token) = token {
                    let before = (
                        settings.secret.is_some(),
                        settings
                            .alerts
                            .iter()
                            .filter(|a| a.secret.is_some())
                            .count(),
                    );
                    fill_streamlabs_links(&mut settings, &token);
                    let after = (
                        settings.secret.is_some(),
                        settings
                            .alerts
                            .iter()
                            .filter(|a| a.secret.is_some())
                            .count(),
                    );
                    if before != after {
                        let _ = persist(app.handle(), &settings);
                    }
                }
            }
            let registered = app
                .global_shortcut()
                .on_shortcut(HOTKEY, |app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        let _ = toggle_all(app);
                    }
                })
                .is_ok();
            runtime.hotkey.store(registered, Ordering::Relaxed);
            connect::serve(app.handle());
            if runtime.settings.lock().expect("settings lock").ai.enabled {
                bridge::start_chat(app.handle());
            }
            restore_session(app.handle().clone());
            build_tray(app.handle())?;
            Ok(())
        })
        .on_window_event(|window, event| match (window.label(), event) {
            // Closing the panel keeps the app running in the tray, overlays and all.
            ("main", WindowEvent::CloseRequested { api, .. }) => {
                api.prevent_close();
                let _ = window.hide();
                if let Some(main) = window.app_handle().get_webview_window("main") {
                    set_panel_awake(&main, false);
                }
            }
            (OVERLAY, WindowEvent::Moved(_)) => {
                schedule_position_save(window.app_handle(), OVERLAY, None);
            }
            (label, WindowEvent::Moved(_)) => {
                if let Some(provider) = alerts::Provider::ALL
                    .into_iter()
                    .find(|value| value.label() == label)
                {
                    schedule_position_save(window.app_handle(), label, Some(provider));
                }
            }
            (OVERLAY, WindowEvent::CloseRequested { .. }) => {
                if let Some(overlay) = window.app_handle().get_webview_window(OVERLAY) {
                    remember_position(window.app_handle(), &overlay, None);
                }
            }
            (OVERLAY, WindowEvent::Destroyed) => {
                window
                    .app_handle()
                    .state::<Runtime>()
                    .locked
                    .store(false, Ordering::Relaxed);
                if let Some(main) = window.app_handle().get_webview_window("main") {
                    let _ = main.emit("overlay-closed", ());
                }
            }
            (label, WindowEvent::CloseRequested { .. }) => {
                if let Some(provider) = alerts::Provider::ALL
                    .into_iter()
                    .find(|provider| provider.label() == label)
                {
                    if let Some(overlay) = window.app_handle().get_webview_window(label) {
                        remember_position(window.app_handle(), &overlay, Some(provider));
                    }
                }
            }
            (label, WindowEvent::Destroyed)
                if alerts::Provider::ALL
                    .iter()
                    .any(|provider| provider.label() == label) =>
            {
                if let Some(main) = window.app_handle().get_webview_window("main") {
                    let _ = main.emit("overlay-closed", ());
                }
            }
            _ => {}
        })
        .invoke_handler(tauri::generate_handler![
            update::check_update,
            update::install_update,
            read_state,
            dashboard,
            clipboard_link,
            save_link,
            show_chat,
            close_chat,
            toggle_lock,
            lock_all,
            alerts::set_screen_sound,
            adjust,
            chat_behavior,
            creator_link,
            chat_source,
            look::set_look,
            look::set_alert_media,
            look::alert_media,
            obs_settings,
            save_obs_settings,
            obs_source_url,
            connect::twitch_login,
            connect::twitch_logout,
            connect::twitch_client,
            connect::streamlabs_connect,
            alerts::alert_test,
            copy_obs_source,
            alerts::alert_dashboard,
            alerts::alert_clipboard,
            alerts::show_alert,
            alerts::alert_lock,
            alerts::close_alert,
            notify::notify_enable,
            notify::notify_new_token,
            notify::notify_copy_token,
            bridge::ai_enable,
            bridge::ai_answer,
            bridge::ai_connect
        ])
        .run(tauri::generate_context!())
        .expect("Não foi possível iniciar o Enquadraê.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_accepts_the_streamlabs_chat_widget() {
        assert!(widget_url(" https://streamlabs.com/widgets/chat-box/a1-z/ ").is_some());
        for valid in [
            "https://streamlabs.com/widgets/chat-box/v1/test-123",
            "https://widgets.streamlabs.com/chat-box/v1/test-123?simulate=1",
            "https://www.streamlabs.com/widgets/chat-box/v1/test_123/",
        ] {
            assert!(widget_url(valid).is_some(), "{valid}");
        }
        for invalid in [
            "https://widgets.streamlabs.com/alert-box/v1/test-123",
            "https://widgets.streamlabs.com/chat-box/v1/",
            "https://widgets.streamlabs.com.invalid/chat-box/v1/test-123",
            "https://streamlabs.com.invalid/widgets/chat-box/a",
            "https://streamlabs.com/widgets/alert-box/a",
            "http://streamlabs.com/widgets/chat-box/a",
            "https://streamlabs.com/widgets/chat-box/a/extra",
            "https://user@streamlabs.com/widgets/chat-box/a",
        ] {
            assert!(widget_url(invalid).is_none(), "{invalid}");
        }
    }

    #[test]
    fn reads_the_streamlabs_account_token() {
        for link in [
            "https://streamlabs.com/widgets/chat-box/v1/ABC123",
            "https://streamlabs.com/alert-box/v3/ABC123",
            "https://streamlabs.com/widgets/alert-box/v1/ABC123",
            "https://streamlabs.com/widgets/viewer-count?token=ABC123",
        ] {
            assert_eq!(
                streamlabs_token(&Url::parse(link).unwrap()).as_deref(),
                Some("ABC123"),
                "{link}"
            );
        }
        assert!(
            streamlabs_token(&Url::parse("https://widget.livepix.gg/embed/x").unwrap()).is_none()
        );
    }

    #[test]
    fn accepts_twitch_channel_names() {
        assert_eq!(twitch_channel("Pdroinho").as_deref(), Some("pdroinho"));
        assert_eq!(
            twitch_channel("https://www.twitch.tv/Pdroinho/videos").as_deref(),
            Some("pdroinho")
        );
        assert_eq!(twitch_channel("#gaules").as_deref(), Some("gaules"));
        assert!(twitch_channel("bad name").is_none());
        assert!(twitch_channel("a").is_none());
    }

    #[cfg(windows)]
    #[test]
    fn protects_link_with_windows_dpapi() {
        let plain = b"local test";
        let encrypted = protect(plain, true).expect("DPAPI");
        assert_ne!(encrypted, plain);
        assert_eq!(
            protect(&encrypted, false).as_deref(),
            Some(plain.as_slice())
        );
    }
}
