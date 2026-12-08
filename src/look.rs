//! Appearance of the app's own chat and alerts. The pages poll `/look` on the local
//! server, so a change in the panel reaches the overlays and OBS within a second or two.

use super::{ensure_sender, persist, publish, snapshot, Runtime, Snapshot};
use serde::{Deserialize, Serialize};
use tauri::{Manager, WebviewWindow};

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ChatLook {
    /// native | strip | sticker
    pub theme: String,
    pub font: u32,
    pub badges: bool,
    pub emotes: bool,
    pub hide_bots: bool,
    pub hide_commands: bool,
    pub align: String,
    /// Messages start at the top and grow down, for a chat placed high on the screen.
    pub from_top: bool,
}

impl Default for ChatLook {
    fn default() -> Self {
        Self {
            theme: "native".into(),
            font: 15,
            badges: true,
            emotes: true,
            hide_bots: true,
            hide_commands: false,
            align: "left".into(),
            from_top: false,
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct AlertLook {
    pub duration: u32,
    pub scale: u32,
    pub follow: bool,
    pub sub: bool,
    pub gift: bool,
    pub bits: bool,
    pub raid: bool,
    pub points: bool,
    pub min_bits: u32,
    pub sound: bool,
    /// sticker | bar | plain
    pub style: String,
}

impl Default for AlertLook {
    fn default() -> Self {
        Self {
            duration: 6,
            scale: 100,
            follow: true,
            sub: true,
            gift: true,
            bits: true,
            raid: true,
            points: true,
            min_bits: 1,
            sound: true,
            style: "plain".into(),
        }
    }
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Look {
    pub chat: ChatLook,
    pub alerts: AlertLook,
}

impl Look {
    pub fn normalize(&mut self) {
        let chat = &mut self.chat;
        if !matches!(chat.theme.as_str(), "native" | "strip" | "sticker") {
            chat.theme = "native".into();
        }
        if !matches!(chat.align.as_str(), "left" | "right") {
            chat.align = "left".into();
        }
        chat.font = chat.font.clamp(11, 30);
        let alerts = &mut self.alerts;
        alerts.duration = alerts.duration.clamp(3, 20);
        alerts.scale = alerts.scale.clamp(60, 160);
        alerts.min_bits = alerts.min_bits.clamp(1, 100_000);
        // Only the big-text alert is offered now.
        alerts.style = "plain".into();
    }
}

/// What the local pages read: appearance plus the channel and chat timing.
pub fn page_config(app: &tauri::AppHandle) -> String {
    let runtime = app.state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    serde_json::json!({
        "channel": settings.twitch,
        "inactivity": settings.prefs.inactivity,
        "arrivals": settings.prefs.arrivals,
        "chat": settings.look.chat,
        "alerts": settings.look.alerts,
    })
    .to_string()
}

#[tauri::command]
pub fn set_look(window: WebviewWindow, look: Look) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        let mut look = look;
        look.normalize();
        settings.look = look;
        persist(app, &settings)?;
    }
    publish(app);
    Ok(snapshot(app))
}
