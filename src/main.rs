#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod alerts;

use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    ptr,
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
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{CryptProtectData, CryptUnprotectData, CRYPT_INTEGER_BLOB},
};

const DASHBOARD: &str = "https://streamlabs.com/dashboard#/widgets/chat-box";
const HOTKEY: &str = "Ctrl+Shift+F9";
const OVERLAY: &str = "chat-overlay";
const WIDGET_STYLE: &str = include_str!("../ui/widget-presentation.js");

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
struct Preferences {
    width: u32,
    height: u32,
    opacity: u32,
    position: Option<(i32, i32)>,
    inactivity: u32,
    arrivals: bool,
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
}

#[derive(Default)]
struct Runtime {
    settings: Mutex<Settings>,
    locked: AtomicBool,
    hotkey: AtomicBool,
    opening: AtomicBool,
    alert_opening: [AtomicBool; 3],
    alert_locked: [AtomicBool; 3],
    pending_moves: Mutex<[Option<tauri::async_runtime::JoinHandle<()>>; 4]>,
}

#[derive(Clone, Serialize)]
struct Snapshot {
    prefs: Preferences,
    saved: bool,
    opened: bool,
    locked: bool,
    shortcut: bool,
    alerts: [alerts::Status; 3],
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
    fs::rename(staging, path).map_err(|err| err.to_string())
}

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
        Some(provider) => &mut settings.alerts[provider.index()].secret,
        None => &mut settings.secret,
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
    let previous = slot.replace(encrypted);
    if let Err(error) = persist(app, &settings) {
        match provider {
            Some(provider) => settings.alerts[provider.index()].secret = previous,
            None => settings.secret = previous,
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
    let settings = runtime.settings.lock().expect("settings lock");
    Snapshot {
        prefs: settings.prefs.clone(),
        saved: settings.secret.is_some(),
        opened: app.get_webview_window(OVERLAY).is_some(),
        locked: runtime.locked.load(Ordering::Relaxed),
        shortcut: runtime.hotkey.load(Ordering::Relaxed),
        alerts: alerts::statuses(app, &settings),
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
    if let Some(monitor) = monitors.iter().find(|monitor| {
        let area = monitor.work_area();
        let p = area.position;
        x >= p.x
            && y >= p.y
            && x < p.x.saturating_add(area.size.width as i32)
            && y < p.y.saturating_add(area.size.height as i32)
    }) {
        let area = monitor.work_area();
        let max_x = area.position.x + area.size.width.saturating_sub(size.width) as i32;
        let max_y = area.position.y + area.size.height.saturating_sub(size.height) as i32;
        let _ = window.set_position(tauri::PhysicalPosition::new(x.min(max_x), y.min(max_y)));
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
    runtime.locked.store(false, Ordering::Relaxed);
    let title = if demo {
        "Exemplo • Arraste para mover"
    } else {
        "Enquadraê • Arraste para mover"
    };
    let starting_opacity = f64::from(prefs.opacity) / 100.0;
    let on_load_script = format!(
        "document.documentElement.style.opacity = {}; if (['streamlabs.com','www.streamlabs.com','widgets.streamlabs.com'].includes(location.hostname)) {{ document.documentElement.style.setProperty('background-color','transparent','important'); if (document.body) document.body.style.setProperty('background-color','transparent','important'); }}",
        starting_opacity
    );
    let remote = url.is_some();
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
        .background_color(tauri::window::Color(0, 0, 0, 0))
        .on_navigation(move |target| {
            if remote {
                widget_url(target.as_str()).is_some()
            } else {
                target.host_str() == Some("tauri.localhost")
            }
        })
        .on_new_window(|_, _| NewWindowResponse::Deny)
        .on_page_load(move |window, payload| {
            if payload.event() == tauri::webview::PageLoadEvent::Finished {
                let _ = window.eval(&on_load_script);
                if remote {
                    let _ = window.eval(&presentation);
                }
            }
        })
        .build()
        .map_err(|_| "Não consegui criar a sobreposição.")?;
    restore_position(&overlay, prefs.position);
    overlay
        .show()
        .map_err(|_| "Não consegui exibir a sobreposição.")?;
    if let Some(url) = url {
        save_widget_url(app, None, &url)?;
    }
    publish(app);
    Ok(snapshot(app))
}

fn remember_position(app: &AppHandle, overlay: &WebviewWindow, provider: Option<alerts::Provider>) {
    if let Ok(position) = overlay.outer_position() {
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
    if let Some(overlay) = window.app_handle().get_webview_window(OVERLAY) {
        overlay
            .close()
            .map_err(|_| "Não consegui fechar a sobreposição.")?;
    }
    Ok(())
}

fn suppress_window_outline(overlay: &WebviewWindow, locked: bool) {
    use windows_sys::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMNCRP_DISABLED, DWMNCRP_USEWINDOWSTYLE, DWMWA_BORDER_COLOR,
        DWMWA_NCRENDERING_POLICY, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DEFAULT,
        DWMWCP_DONOTROUND,
    };

    let Ok(hwnd) = overlay.hwnd() else {
        return;
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, GWL_STYLE,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_CAPTION,
        WS_EX_CLIENTEDGE, WS_EX_STATICEDGE, WS_EX_WINDOWEDGE, WS_THICKFRAME,
    };
    let hwnd = hwnd.0.cast();
    // Tao can retain WS_BORDER on a transparent window after removing decorations.
    unsafe {
        let current = GetWindowLongPtrW(hwnd, GWL_STYLE);
        let style = if locked {
            current & !((WS_CAPTION | WS_THICKFRAME) as isize)
        } else {
            current | WS_CAPTION as isize
        };
        SetWindowLongPtrW(hwnd, GWL_STYLE, style);
        if locked {
            let edges = (WS_EX_CLIENTEDGE | WS_EX_STATICEDGE | WS_EX_WINDOWEDGE) as isize;
            let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, current & !edges);
        }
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
    let border = if locked {
        0xffff_fffe_u32
    } else {
        0xffff_ffff_u32
    };
    let corner = if locked {
        DWMWCP_DONOTROUND
    } else {
        DWMWCP_DEFAULT
    } as u32;
    let policy = if locked {
        DWMNCRP_DISABLED
    } else {
        DWMNCRP_USEWINDOWSTYLE
    } as u32;
    for (attribute, value) in [
        (DWMWA_NCRENDERING_POLICY, policy),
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
}

fn set_overlay_lock(overlay: &WebviewWindow, locked: bool) -> Result<(), String> {
    overlay
        .set_decorations(!locked)
        .map_err(|_| "Não consegui mudar a barra da sobreposição.")?;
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

#[tauri::command]
fn copy_obs_source(
    window: WebviewWindow,
    provider: Option<alerts::Provider>,
) -> Result<(), String> {
    ensure_sender(&window)?;
    let runtime = window.app_handle().state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    let encrypted = match provider {
        Some(provider) => settings.alerts[provider.index()].secret.as_deref(),
        None => settings.secret.as_deref(),
    };
    let url = encrypted
        .and_then(|bytes| protect(bytes, false))
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .and_then(|value| match provider {
            Some(provider) => provider.parse_url(&value),
            None => widget_url(&value),
        })
        .ok_or("Salve o link do widget em Sobreposições antes de copiar.")?;
    drop(settings);
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(url.as_str()))
        .map_err(|_| "Não consegui copiar a URL para a área de transferência.".into())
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
    tauri::Builder::default()
        .manage(Runtime::default())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .setup(|app| {
            let runtime = app.state::<Runtime>();
            if let Some(mut saved) = config(app.handle())
                .ok()
                .and_then(|path| fs::read(path).ok())
                .and_then(|bytes| serde_json::from_slice::<Settings>(&bytes).ok())
            {
                saved.prefs.normalize();
                *runtime.settings.lock().expect("settings lock") = saved;
            }
            runtime
                .settings
                .lock()
                .expect("settings lock")
                .alerts
                .resize_with(alerts::Provider::ALL.len(), Default::default);
            let registered = app
                .global_shortcut()
                .on_shortcut(HOTKEY, |app, _, event| {
                    if event.state == ShortcutState::Pressed {
                        let _ = toggle(app);
                    }
                })
                .is_ok();
            runtime.hotkey.store(registered, Ordering::Relaxed);
            Ok(())
        })
        .on_window_event(|window, event| match (window.label(), event) {
            ("main", WindowEvent::CloseRequested { .. }) => {
                for provider in alerts::Provider::ALL {
                    if let Some(overlay) = window.app_handle().get_webview_window(provider.label())
                    {
                        let _ = overlay.close();
                    }
                }
                if let Some(overlay) = window.app_handle().get_webview_window(OVERLAY) {
                    let _ = overlay.close();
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
            read_state,
            dashboard,
            clipboard_link,
            save_link,
            show_chat,
            close_chat,
            toggle_lock,
            adjust,
            chat_behavior,
            creator_link,
            copy_obs_source,
            alerts::alert_dashboard,
            alerts::alert_clipboard,
            alerts::show_alert,
            alerts::alert_lock,
            alerts::close_alert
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
