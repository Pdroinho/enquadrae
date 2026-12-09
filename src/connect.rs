//! Account connections: the local page server, Twitch login and the Streamlabs sign-in
//! window that reads the widget link from the dashboard.

use super::{
    ensure_sender, persist, protect, publish, save_widget_url, snapshot, streamlabs_token, Runtime,
    Snapshot, BROWSER_ARGS, LOCAL_PORT,
};
use serde::{Deserialize, Serialize};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::atomic::Ordering,
};
use tauri::{
    webview::{NewWindowResponse, PageLoadEvent},
    AppHandle, Manager, Url, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

const TWITCH_CHAT: &str = include_str!("../ui/twitch-chat.html");
const TWITCH_ALERTS: &str = include_str!("../ui/twitch-alerts.html");
const SOUNDS: &str = include_str!("../ui/sounds.js");
const VIEWERS: &str = include_str!("../ui/viewers.html");
const TWITCH_LOGIN: &str = "twitch-login";
const STREAMLABS_LOGIN: &str = "streamlabs-login";
/// Twitch requires every app with a login to be registered at dev.twitch.tv. The ID is
/// public (it ships in every login URL); it comes from the build environment or the
/// `twitch_client_id` field of settings.json.
const BUILT_IN_CLIENT_ID: Option<&str> = option_env!("ENQUADRAE_TWITCH_CLIENT_ID");
const SCOPES: &str =
    "moderator:read:followers channel:read:subscriptions bits:read channel:read:redemptions";
/// The page the login window lands on after Twitch, before the fragment is read.
const SIGNAL_HOST: &str = "enquadrae.invalid";
/// Ends the headers of an HTTP request.
const BLANK_LINE: &str = "\r\n\r\n";

#[derive(Clone, Deserialize, Serialize)]
pub struct TwitchAccount {
    token: Vec<u8>,
    pub login: String,
    user_id: String,
    /// Logged in with the extra permissions the AI assistant needs.
    #[serde(default)]
    pub extended: bool,
}

/// Extra permissions, asked only when the person turns the AI assistant on.
const AI_SCOPES: &str = "channel:manage:broadcast user:write:chat moderator:manage:announcements channel:manage:polls clips:edit moderator:manage:shoutouts moderator:manage:banned_users moderator:manage:chat_messages moderator:manage:chat_settings channel:manage:predictions channel:manage:raids channel:manage:vips channel:manage:moderators channel:edit:commercial";

/// Client ID, token, user id and login of the signed-in account.
pub fn twitch_auth(app: &AppHandle) -> Option<(String, String, String, String)> {
    let client_id = client_id(app)?;
    let runtime = app.state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    let account = settings.twitch_account.as_ref()?;
    let token = String::from_utf8(protect(&account.token, false)?).ok()?;
    Some((client_id, token, account.user_id.clone(), account.login.clone()))
}

fn redirect_uri() -> String {
    format!("http://localhost:{LOCAL_PORT}/twitch-auth")
}

fn client_id(app: &AppHandle) -> Option<String> {
    let runtime = app.state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    settings
        .twitch_client_id
        .clone()
        .or_else(|| BUILT_IN_CLIENT_ID.map(str::to_owned))
        .filter(|id| !id.trim().is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric()))
}

fn page(body: &str, csp: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nContent-Security-Policy: {csp}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

fn header<'a>(request: &'a str, name: &str) -> Option<&'a str> {
    request.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

/// The login for the alert page. Only same-origin requests from this server get it.
fn session_json(app: &AppHandle) -> Option<String> {
    let client_id = client_id(app)?;
    let runtime = app.state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    let account = settings.twitch_account.as_ref()?;
    let token = String::from_utf8(protect(&account.token, false)?).ok()?;
    Some(
        serde_json::json!({
            "client_id": client_id,
            "token": token,
            "user_id": account.user_id,
            "login": account.login,
        })
        .to_string(),
    )
}

fn respond(app: &AppHandle, request: &str) -> String {
    let not_found =
        || "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_owned();
    // Refuse other host names, so a web page cannot reach this server by DNS rebinding.
    let host = header(request, "host").unwrap_or_default();
    if host != format!("127.0.0.1:{LOCAL_PORT}") && host != format!("localhost:{LOCAL_PORT}") {
        return not_found();
    }
    if let Some(rest) = request.strip_prefix("POST ") {
        let (head, body) = request.split_once(BLANK_LINE).unwrap_or((request, ""));
        return match rest.split(' ').next() {
            Some("/notify") => super::notify::receive(app, body, |name| {
                header(head, name).map(str::to_owned)
            }),
            Some("/mcp") => super::bridge::receive(app, body, |name| {
                header(head, name).map(str::to_owned)
            }),
            _ => not_found(),
        };
    }
    let Some(path) = request
        .strip_prefix("GET ")
        .and_then(|rest| rest.split(' ').next())
    else {
        return not_found();
    };
    let route = path.split('?').next().unwrap_or_default();
    if let Some(key) = route.strip_prefix("/alert-media/") {
        return match super::look::media(app, key) {
            Some(body) => format!(
                "HTTP/1.1 200 OK\r\nContent-Type: text/plain; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            ),
            None => not_found(),
        };
    }
    match route {
        "/chat" | "/twitch" => page(
            TWITCH_CHAT,
            "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src https://static-cdn.jtvnw.net https://cdn.7tv.app https://cdn.betterttv.net https://cdn.frankerfacez.com; connect-src 'self' wss://irc-ws.chat.twitch.tv https://api.twitch.tv https://7tv.io https://api.betterttv.net",
        ),
        "/viewers" => page(VIEWERS, "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'"),
        "/viewers-count" => {
            let body = super::bridge::viewers_json(app);
            format!(
                "HTTP/1.1 200 OK
Content-Type: application/json
Cache-Control: no-store
Content-Length: {}
Connection: close

{body}",
                body.len()
            )
        }
        "/notices" => super::notify::list(app, path.split_once('?').map_or("", |(_, q)| q)),
        "/look" => {
            let body = super::look::page_config(app);
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
        }
        "/alerts" | "/twitch-alerts" => page(
            &TWITCH_ALERTS.replacen("<script>", &format!("<script>{SOUNDS}</script>
<script>"), 1),
            "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; media-src data:; img-src data:; connect-src 'self' wss://irc-ws.chat.twitch.tv wss://eventsub.wss.twitch.tv https://api.twitch.tv",
        ),
        // Twitch puts the token in the fragment, which never reaches the server. The page
        // reads it, checks it with Twitch and hands it to the login window's navigation.
        "/twitch-auth" => page(
            &format!(
                r#"<!doctype html><meta charset="utf-8"><title>Twitch</title><body style="background:#17131f;color:#f3edff;font:15px Segoe UI,sans-serif;display:grid;place-items:center;height:100vh;margin:0">Conectando…<script>
(async () => {{
  const hash = new URLSearchParams(location.hash.slice(1));
  const query = new URLSearchParams(location.search);
  const out = new URLSearchParams({{ state: hash.get('state') || query.get('state') || '' }});
  const token = hash.get('access_token');
  if (token) {{
    try {{
      const reply = await fetch('https://id.twitch.tv/oauth2/validate', {{ headers: {{ Authorization: 'OAuth ' + token }} }});
      const info = await reply.json();
      if (!reply.ok) throw new Error(info.message);
      out.set('token', token); out.set('login', info.login); out.set('user_id', info.user_id);
    }} catch (error) {{ out.set('error', String(error.message || error)); }}
  }} else {{
    out.set('error', query.get('error_description') || 'Login cancelado.');
  }}
  location.replace('https://{SIGNAL_HOST}/twitch?' + out);
}})();
</script>"#
            ),
            "default-src 'none'; script-src 'unsafe-inline'; connect-src https://id.twitch.tv",
        ),
        "/twitch-session" => {
            if header(request, "sec-fetch-site") != Some("same-origin") {
                return not_found();
            }
            let body = session_json(app).unwrap_or_else(|| "null".into());
            format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            )
        }
        _ => not_found(),
    }
}

/// Serves the Twitch pages on localhost so both the overlays and OBS can load them.
pub fn serve(app: &AppHandle) {
    let runtime = app.state::<Runtime>();
    // "localhost" may resolve to IPv6 first, so listen on both loopback addresses.
    let listeners: Vec<TcpListener> = ["127.0.0.1", "::1"]
        .into_iter()
        .filter_map(|ip| TcpListener::bind((ip, LOCAL_PORT)).ok())
        .collect();
    if listeners.is_empty() {
        return;
    }
    runtime.local_pages.store(true, Ordering::Relaxed);
    for listener in listeners {
        let app = app.clone();
        std::thread::spawn(move || {
            for mut stream in listener.incoming().flatten() {
                // A thread each: an AI request may wait for the person to allow it.
                let app = app.clone();
                std::thread::spawn(move || {
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                    let request = read_request(&mut stream);
                    let _ = stream.write_all(respond(&app, &request).as_bytes());
                });
            }
        });
    }
}

/// Reads the headers and, for a POST, the body its Content-Length announces (capped).
fn read_request(stream: &mut impl Read) -> String {
    const HEAD_MAX: usize = 8192;
    const BODY_MAX: usize = 8192;
    let mut data = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk).unwrap_or(0);
        if read == 0 {
            break;
        }
        data.extend_from_slice(&chunk[..read]);
        let Some(end) = data.windows(4).position(|w| w == BLANK_LINE.as_bytes()) else {
            if data.len() > HEAD_MAX {
                break;
            }
            continue;
        };
        if !data.starts_with(b"POST ") {
            break;
        }
        let head = String::from_utf8_lossy(&data[..end]);
        let length = header(&head, "content-length")
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or(0);
        if length > BODY_MAX {
            data.truncate(end + 4);
            break;
        }
        if data.len() >= end + 4 + length {
            data.truncate(end + 4 + length);
            break;
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

fn random_state() -> String {
    use std::hash::{BuildHasher, Hasher};
    // RandomState is seeded from the OS random source, enough for an anti-CSRF state.
    (0..2)
        .map(|_| {
            let mut hasher = std::collections::hash_map::RandomState::new().build_hasher();
            hasher.write_u128(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos(),
            );
            format!("{:016x}", hasher.finish())
        })
        .collect()
}

fn close_later(app: &AppHandle, label: &'static str) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(150)).await;
        if let Some(window) = app.get_webview_window(label) {
            let _ = window.close();
        }
    });
}

fn notify(app: &AppHandle, message: &str, error: bool) {
    use tauri::Emitter;
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.emit(
            "connect-result",
            serde_json::json!({ "text": message, "error": error }),
        );
    }
    publish(app);
}

fn finish_twitch(app: &AppHandle, url: &Url, expected_state: &str, extended: bool) {
    let query: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    let result = (|| {
        if query.get("state").map(String::as_str) != Some(expected_state) {
            return Err("O login da Twitch não confere. Tente de novo.".to_owned());
        }
        if let Some(error) = query.get("error") {
            return Err(format!("A Twitch não concluiu o login: {error}"));
        }
        let (Some(token), Some(login), Some(user_id)) =
            (query.get("token"), query.get("login"), query.get("user_id"))
        else {
            return Err("A Twitch não devolveu a conta.".to_owned());
        };
        let login = super::twitch_channel(login).ok_or("Conta da Twitch inválida.")?;
        let token =
            protect(token.as_bytes(), true).ok_or("O Windows não conseguiu proteger o login.")?;
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        settings.twitch_account = Some(TwitchAccount {
            token,
            login: login.clone(),
            user_id: user_id.clone(),
            extended,
        });
        settings.twitch = Some(login.clone());
        if settings.secret.is_none() {
            settings.source = super::ChatSource::Twitch;
        }
        persist(app, &settings)?;
        Ok(login)
    })();
    match result {
        Ok(login) => notify(
            app,
            &format!("Conectado como {login}."),
            false,
        ),
        Err(error) => notify(app, &error, true),
    }
    close_later(app, TWITCH_LOGIN);
}

#[tauri::command]
pub async fn twitch_login(window: WebviewWindow, extended: Option<bool>) -> Result<(), String> {
    ensure_sender(&window)?;
    let app = window.app_handle().clone();
    if !app.state::<Runtime>().local_pages.load(Ordering::Relaxed) {
        return Err(format!(
            "A porta local {LOCAL_PORT} está ocupada. Feche outro Enquadraê e reinicie o app."
        ));
    }
    let client_id = client_id(&app).ok_or(
        "Falta o Client ID da Twitch. Cadastre o app em dev.twitch.tv e informe o ID no Enquadraê.",
    )?;
    if let Some(previous) = app.get_webview_window(TWITCH_LOGIN) {
        let _ = previous.set_focus();
        return Ok(());
    }
    let state = random_state();
    let extended = extended.unwrap_or_else(|| {
        let runtime = app.state::<Runtime>();
        let settings = runtime.settings.lock().expect("settings lock");
        settings.twitch_account.as_ref().is_some_and(|account| account.extended)
    });
    let scopes = if extended { format!("{SCOPES} {AI_SCOPES}") } else { SCOPES.to_owned() };
    let mut authorize = Url::parse("https://id.twitch.tv/oauth2/authorize").expect("Twitch URL");
    authorize
        .query_pairs_mut()
        .append_pair("response_type", "token")
        .append_pair("client_id", &client_id)
        .append_pair("redirect_uri", &redirect_uri())
        .append_pair("scope", &scopes)
        .append_pair("state", &state)
        .append_pair("force_verify", "true");
    let handle = app.clone();
    WebviewWindowBuilder::new(&app, TWITCH_LOGIN, WebviewUrl::External(authorize))
        .title("Entrar com a Twitch")
        .inner_size(500.0, 720.0)
        .center()
        .additional_browser_args(BROWSER_ARGS)
        .on_navigation(move |target| {
            if target.host_str() == Some(SIGNAL_HOST) {
                finish_twitch(&handle, target, &state, extended);
                return false;
            }
            true
        })
        .build()
        .map_err(|_| "Não consegui abrir o login da Twitch.")?;
    Ok(())
}

#[tauri::command]
pub fn twitch_logout(window: WebviewWindow) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        settings.twitch_account = None;
        persist(app, &settings)?;
    }
    publish(app);
    Ok(snapshot(app))
}

#[tauri::command]
pub fn twitch_client(window: WebviewWindow, id: String) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    let id = id.trim().to_owned();
    if id.len() < 20 || !id.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err("Esse não parece um Client ID da Twitch.".into());
    }
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        settings.twitch_client_id = Some(id);
        persist(app, &settings)?;
    }
    publish(app);
    Ok(snapshot(app))
}

/// Looks for a widget link on the Streamlabs dashboard and hands it to the app through a
/// navigation the window refuses. The link fills chat, alerts and viewers at once.
const STREAMLABS_SCAN: &str = r#"
(() => {
  if (window.__enquadraeScan) return;
  window.__enquadraeScan = true;
  const pattern = /https:\/\/(?:www\.)?streamlabs\.com\/(?:widgets\/)?(?:chat-box|alert-box|viewer-count)\/(?:v\d+\/)?[A-Za-z0-9_\-.~]{8,}|https:\/\/(?:www\.)?streamlabs\.com\/widgets\/[a-z-]+\?token=[A-Za-z0-9_\-.~]{8,}/;
  const started = Date.now();
  // Guide the person: a banner on the login pages, and a cover over the dashboard so
  // nobody gets lost in it while the link is read.
  const css = `#enq-bar{position:fixed;z-index:2147483647;left:0;right:0;top:0;display:flex;gap:10px;align-items:center;padding:10px 16px;background:#1b1424;color:#fff;font:600 14px/1.3 "Segoe UI",sans-serif;border-bottom:3px solid #b98bff}
#enq-bar b{color:#d6bcff}#enq-cover{position:fixed;z-index:2147483647;inset:0;display:grid;place-content:center;gap:14px;text-align:center;background:#141019;color:#fff;font:600 16px/1.4 "Segoe UI",sans-serif}
#enq-cover h1{margin:0;font:700 26px/1.1 "Segoe UI",sans-serif}#enq-cover p{margin:0;color:#b9b0c6;font-weight:500}
#enq-spin{justify-self:center;width:34px;height:34px;border-radius:50%;border:4px solid #3a2d4d;border-top-color:#b98bff;animation:enq 0.8s linear infinite}@keyframes enq{to{transform:rotate(360deg)}}`;
  const guide = () => {
    if (!document.body) return;
    if (!document.getElementById('enq-style')) { const st = document.createElement('style'); st.id = 'enq-style'; st.textContent = css; document.head.append(st); }
    const dash = location.pathname.startsWith('/dashboard');
    let bar = document.getElementById('enq-bar'), cover = document.getElementById('enq-cover');
    if (dash) {
      bar?.remove();
      if (!cover) { cover = document.createElement('div'); cover.id = 'enq-cover';
        cover.innerHTML = '<div id="enq-spin"></div><h1>Conectando ao Enquadraê…</h1><p>Lendo seus widgets do Streamlabs. Não precisa fazer nada,<br>esta janela fecha sozinha.</p>';
        document.body.append(cover); }
    } else {
      cover?.remove();
      if (!bar) { bar = document.createElement('div'); bar.id = 'enq-bar';
        bar.innerHTML = '<span><b>Enquadraê:</b> entre na sua conta do Streamlabs (pode ser com a Twitch). Depois disso, a janela fecha sozinha.</span>';
        document.body.append(bar); document.body.style.paddingTop = '48px'; }
    }
  };
  guide();
  const timer = setInterval(() => {
    if (!location.hostname.endsWith('streamlabs.com')) return;
    guide();
    const values = [...document.querySelectorAll('input, textarea')].map(field => field.value);
    const found = values.map(value => pattern.exec(value)?.[0]).find(Boolean)
      || pattern.exec(document.body?.innerHTML || '')?.[0];
    if (found) {
      clearInterval(timer);
      location.href = 'https://enquadrae.invalid/streamlabs?url=' + encodeURIComponent(found.replace(/&amp;/g, '&'));
      return;
    }
    if (location.pathname.startsWith('/dashboard') && !location.hash.includes('widgets/chat-box') && Date.now() - started > 4000) {
      location.hash = '#/widgets/chat-box';
    }
  }, 800);
})();
"#;

#[tauri::command]
pub async fn streamlabs_connect(window: WebviewWindow) -> Result<(), String> {
    ensure_sender(&window)?;
    let app = window.app_handle().clone();
    if let Some(previous) = app.get_webview_window(STREAMLABS_LOGIN) {
        let _ = previous.set_focus();
        return Ok(());
    }
    let start =
        Url::parse("https://streamlabs.com/dashboard#/widgets/chat-box").expect("Streamlabs URL");
    let handle = app.clone();
    WebviewWindowBuilder::new(&app, STREAMLABS_LOGIN, WebviewUrl::External(start))
        .title("Conectar Streamlabs")
        .inner_size(560.0, 760.0)
        .center()
        .additional_browser_args(BROWSER_ARGS)
        .on_navigation(move |target| {
            if target.host_str() != Some(SIGNAL_HOST) {
                return true;
            }
            let link = target
                .query_pairs()
                .find(|(name, _)| name == "url")
                .and_then(|(_, value)| Url::parse(&value).ok());
            match link.as_ref().and_then(streamlabs_token) {
                Some(token) => {
                    let chat = Url::parse(&format!(
                        "https://streamlabs.com/widgets/chat-box/v1/{token}"
                    ))
                    .expect("chat URL");
                    match save_widget_url(&handle, None, &chat) {
                        Ok(()) => notify(
                            &handle,
                            "Streamlabs conectado. Chat, alertas e contador foram preenchidos.",
                            false,
                        ),
                        Err(error) => notify(&handle, &error, true),
                    }
                }
                None => notify(
                    &handle,
                    "Não encontrei o link do widget. Copie a URL no painel e cole no Enquadraê.",
                    true,
                ),
            }
            close_later(&handle, STREAMLABS_LOGIN);
            false
        })
        // Social logins (Twitch, YouTube…) open pop-ups that report back to this window.
        .on_new_window(|_, _| NewWindowResponse::Allow)
        .on_page_load(|window, payload| {
            if payload.event() == PageLoadEvent::Finished {
                let _ = window.eval(STREAMLABS_SCAN);
            }
        })
        .build()
        .map_err(|_| "Não consegui abrir o login do Streamlabs.")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_post_body_across_packets() {
        struct Chunks(Vec<&'static [u8]>);
        impl Read for Chunks {
            fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
                if self.0.is_empty() {
                    return Ok(0);
                }
                let part = self.0.remove(0);
                out[..part.len()].copy_from_slice(part);
                Ok(part.len())
            }
        }
        let mut stream = Chunks(vec![
            b"POST /notify HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 13\r\n\r\n",
            b"{\"text\":\"o",
            b"i\"}extra",
        ]);
        let request = read_request(&mut stream);
        assert!(request.ends_with("\r\n\r\n{\"text\":\"oi\"}"));
        let mut get = Chunks(vec![b"GET /look HTTP/1.1\r\nHost: x\r\n\r\n", b"never"]);
        assert!(read_request(&mut get).ends_with("\r\n\r\n"));
    }
}
