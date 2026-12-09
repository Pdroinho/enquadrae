//! Notices from other apps on this computer (Stream Deck, n8n, scripts). Off by default.
//! A sender posts to `http://127.0.0.1:<port>/notify` with the password from the panel;
//! the alert overlay shows the notice as a card. Browsers are always refused.

use super::{ensure_sender, persist, publish, snapshot, Runtime, Snapshot};
use serde::{Deserialize, Serialize};
use std::{collections::VecDeque, sync::Mutex, time::Instant};
use tauri::{AppHandle, Manager, WebviewWindow};

const TITLE_MAX: usize = 40;
const TEXT_MAX: usize = 160;
const BODY_MAX: usize = 2048;
/// At most this many notices in `WINDOW_SECS`; more are refused until it frees up.
const BURST: usize = 5;
const WINDOW_SECS: u64 = 10;

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct NotifySettings {
    pub enabled: bool,
    pub token: String,
}

#[derive(Default)]
pub struct Inbox {
    items: VecDeque<(u64, String, String)>,
    last: u64,
    recent: VecDeque<Instant>,
}

pub type SharedInbox = Mutex<Inbox>;

pub fn new_token() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}

/// Compares without stopping at the first different byte.
pub fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// Plain text only: no control characters, collapsed spaces, capped length.
pub fn clean(text: &str, max: usize) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    flat.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max)
        .collect()
}

pub fn reply(status: &str, body: &str) -> String {
    format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

pub fn error(status: &str, message: &str) -> String {
    reply(status, &serde_json::json!({ "error": message }).to_string())
}

/// Reads `{"title": "...", "text": "..."}` or a plain-text body.
fn parse(body: &str) -> Option<(String, String)> {
    let (title, text) = match serde_json::from_str::<serde_json::Value>(body) {
        Ok(value) if value.is_object() => (
            value["title"].as_str().unwrap_or_default().to_owned(),
            value["text"].as_str().unwrap_or_default().to_owned(),
        ),
        Ok(_) => return None,
        Err(_) => (String::new(), body.to_owned()),
    };
    let (title, text) = (clean(&title, TITLE_MAX), clean(&text, TEXT_MAX));
    (!title.is_empty() || !text.is_empty()).then_some((title, text))
}

/// `POST /notify`.
pub fn receive(app: &AppHandle, body: &str, header: impl Fn(&str) -> Option<String>) -> String {
    // Browsers always send Origin on a POST: no web page may send notices.
    if header("origin").is_some() {
        return error("403 Forbidden", "Pedidos de navegador não são aceitos.");
    }
    let runtime = app.state::<Runtime>();
    let (enabled, token) = {
        let settings = runtime.settings.lock().expect("settings lock");
        (settings.notify.enabled, settings.notify.token.clone())
    };
    if !enabled || token.is_empty() {
        return error("403 Forbidden", "Avisos de outros apps estão desligados no Enquadraê.");
    }
    let given = header("authorization")
        .and_then(|value| value.strip_prefix("Bearer ").map(|t| t.trim().to_owned()))
        .unwrap_or_default();
    if !same(&given, &token) {
        return error("401 Unauthorized", "Senha errada.");
    }
    let Some((title, text)) = (body.len() <= BODY_MAX).then(|| parse(body)).flatten() else {
        return error("400 Bad Request", "Mande {\"title\": \"...\", \"text\": \"...\"}.");
    };
    match push(app, title, text) {
        Ok(id) => reply("202 Accepted", &serde_json::json!({ "ok": true, "id": id }).to_string()),
        Err(message) => error("429 Too Many Requests", message),
    }
}

/// Queues a notice for the alert page, within the rate limit.
pub fn push(app: &AppHandle, title: String, text: String) -> Result<u64, &'static str> {
    let runtime = app.state::<Runtime>();
    let mut inbox = runtime.inbox.lock().expect("inbox lock");
    let now = Instant::now();
    while inbox
        .recent
        .front()
        .is_some_and(|at| now.duration_since(*at).as_secs() >= WINDOW_SECS)
    {
        inbox.recent.pop_front();
    }
    if inbox.recent.len() >= BURST {
        return Err("Muitos avisos seguidos. Espere alguns segundos.");
    }
    inbox.recent.push_back(now);
    inbox.last += 1;
    let id = inbox.last;
    inbox.items.push_back((id, title, text));
    if inbox.items.len() > 20 {
        inbox.items.pop_front();
    }
    Ok(id)
}

/// `GET /notices?after=N` for the alert page: notices newer than `after`.
pub fn list(app: &AppHandle, query: &str) -> String {
    let after = query
        .split('&')
        .find_map(|pair| pair.strip_prefix("after="))
        .and_then(|value| value.parse::<u64>().ok());
    let runtime = app.state::<Runtime>();
    let inbox = runtime.inbox.lock().expect("inbox lock");
    let items: Vec<_> = match after {
        Some(after) => inbox
            .items
            .iter()
            .filter(|(id, ..)| *id > after)
            .map(|(id, title, text)| serde_json::json!({ "id": id, "title": title, "text": text }))
            .collect(),
        None => Vec::new(),
    };
    reply("200 OK", &serde_json::json!({ "last": inbox.last, "items": items }).to_string())
}

fn update(window: &WebviewWindow, change: impl FnOnce(&mut NotifySettings)) -> Result<Snapshot, String> {
    ensure_sender(window)?;
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        change(&mut settings.notify);
        if settings.notify.token.is_empty() {
            settings.notify.token = new_token();
        }
        persist(app, &settings)?;
    }
    publish(app);
    Ok(snapshot(app))
}

#[tauri::command]
pub fn notify_enable(window: WebviewWindow, on: bool) -> Result<Snapshot, String> {
    update(&window, |notify| notify.enabled = on)
}

#[tauri::command]
pub fn notify_new_token(window: WebviewWindow) -> Result<Snapshot, String> {
    update(&window, |notify| notify.token = new_token())
}

#[tauri::command]
pub fn notify_copy_token(window: WebviewWindow) -> Result<(), String> {
    update(&window, |_| {})?;
    let token = {
        let runtime = window.app_handle().state::<Runtime>();
        let settings = runtime.settings.lock().expect("settings lock");
        settings.notify.token.clone()
    };
    arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.set_text(token))
        .map_err(|_| "Não consegui copiar a senha.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_json_and_plain_text() {
        assert_eq!(
            parse(r#"{"title":"Build","text":"pronto <b>ok</b>"}"#),
            Some(("Build".into(), "pronto <b>ok</b>".into()))
        );
        assert_eq!(parse("  oi\n\tlive  "), Some((String::new(), "oi live".into())));
        assert_eq!(parse(r#"{"title":"","text":""}"#), None);
        assert_eq!(parse("[1,2]"), None);
        assert_eq!(parse(&"a".repeat(500)).unwrap().1.len(), TEXT_MAX);
    }

    #[test]
    fn compares_tokens() {
        assert!(same("abc", "abc"));
        assert!(!same("abc", "abd"));
        assert!(!same("abc", "ab"));
        assert_eq!(new_token().len(), 64);
    }
}
