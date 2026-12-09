//! Appearance of the app's own chat and alerts. The pages poll `/look` on the local
//! server, so a change in the panel reaches the overlays and OBS within a second or two.

use super::{ensure_sender, persist, publish, snapshot, Runtime, Snapshot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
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
    /// kalimba | moeda | sino | bolha | digital | custom
    pub sound_kind: String,
    pub volume: u32,
    /// The person's own sound as a data:audio URL, kept small.
    pub sound_file: String,
    /// GIF or picture shown above the text: "all" for every alert, or one per event.
    pub images: BTreeMap<String, String>,
    /// The person's own line per event, in place of "começou a seguir!" and the like.
    pub texts: BTreeMap<String, String>,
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
            sound_kind: "kalimba".into(),
            volume: 70,
            sound_file: String::new(),
            images: BTreeMap::new(),
            texts: BTreeMap::new(),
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

/// About 1 MB of audio once base64 is undone.
pub const MAX_SOUND: usize = 1_400_000;

/// About 2 MB of picture once base64 is undone.
pub const MAX_IMAGE: usize = 2_800_000;
pub const IMAGE_KEYS: [&str; 7] = ["all", "follow", "sub", "gift", "bits", "raid", "points"];

/// Cheap fingerprint so pages fetch a file again only when it changed.
fn version(data: &str) -> String {
    let bytes = data.as_bytes();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    let tail = bytes.len().saturating_sub(4096);
    for byte in bytes.iter().take(4096).chain(&bytes[tail..]) {
        hash = (hash ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3);
    }
    format!("{:x}-{hash:x}", bytes.len())
}

/// The look without the sound and picture files (they can be megabytes), plus a version
/// for each file so readers fetch one again only when it changed.
pub fn light(look: &mut Look) -> (Look, BTreeMap<String, String>) {
    let images = std::mem::take(&mut look.alerts.images);
    let sound = std::mem::take(&mut look.alerts.sound_file);
    let copy = look.clone();
    let mut media: BTreeMap<String, String> =
        images.iter().map(|(key, image)| (key.clone(), version(image))).collect();
    if !sound.is_empty() {
        media.insert("sound".into(), version(&sound));
    }
    look.alerts.images = images;
    look.alerts.sound_file = sound;
    (copy, media)
}

/// The sound or a picture as a data URL, for the panel.
#[tauri::command]
pub fn alert_media(window: WebviewWindow, key: String) -> Result<Option<String>, String> {
    ensure_sender(&window)?;
    Ok(media(window.app_handle(), &key))
}

/// Saves or removes the sound ("sound") or a picture ("all", "follow"...).
#[tauri::command]
pub fn set_alert_media(window: WebviewWindow, key: String, data: Option<String>) -> Result<Snapshot, String> {
    ensure_sender(&window)?;
    let app = window.app_handle();
    {
        let runtime = app.state::<Runtime>();
        let mut settings = runtime.settings.lock().expect("settings lock");
        let previous = settings.look.clone();
        let alerts = &mut settings.look.alerts;
        let data = data.unwrap_or_default();
        let adding = !data.is_empty();
        if key == "sound" {
            alerts.sound_file = data;
            alerts.sound_kind = if alerts.sound_file.is_empty() { "kalimba" } else { "custom" }.into();
        } else if IMAGE_KEYS.contains(&key.as_str()) {
            if data.is_empty() {
                alerts.images.remove(&key);
            } else {
                alerts.images.insert(key.clone(), data);
            }
        } else {
            return Err("Arquivo desconhecido.".into());
        }
        settings.look.normalize();
        let kept = if key == "sound" {
            !settings.look.alerts.sound_file.is_empty()
        } else {
            settings.look.alerts.images.contains_key(&key)
        };
        if adding && !kept {
            settings.look = previous;
            return Err("Esse arquivo não serve. Use um menor ou de outro formato.".into());
        }
        persist(app, &settings)?;
    }
    publish(app);
    Ok(snapshot(app))
}

/// The sound or a picture, as a data URL, for the alert page.
pub fn media(app: &tauri::AppHandle, key: &str) -> Option<String> {
    let runtime = app.state::<Runtime>();
    let settings = runtime.settings.lock().expect("settings lock");
    let alerts = &settings.look.alerts;
    let data = if key == "sound" { &alerts.sound_file } else { alerts.images.get(key)? };
    (!data.is_empty()).then(|| data.clone())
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
        alerts.volume = alerts.volume.min(100);
        if !alerts.sound_file.starts_with("data:audio/") || alerts.sound_file.len() > MAX_SOUND {
            alerts.sound_file.clear();
        }
        alerts.texts.retain(|key, text| {
            *text = text.trim().chars().filter(|c| !c.is_control()).take(120).collect();
            // "<event>" is the main line; "<event>_title" and "<event>_detail" the small ones.
            let base = key.strip_suffix("_title").or_else(|| key.strip_suffix("_detail")).unwrap_or(key);
            base != "all" && IMAGE_KEYS.contains(&base) && !text.is_empty()
        });
        alerts.images.retain(|key, image| {
            IMAGE_KEYS.contains(&key.as_str())
                && image.len() <= MAX_IMAGE
                && ["data:image/gif;", "data:image/png;", "data:image/webp;", "data:image/jpeg;"]
                    .iter()
                    .any(|kind| image.starts_with(kind))
        });
        if !matches!(alerts.sound_kind.as_str(), "kalimba" | "moeda" | "sino" | "bolha" | "digital" | "custom")
            || (alerts.sound_kind == "custom" && alerts.sound_file.is_empty())
        {
            alerts.sound_kind = "kalimba".into();
        }
        // Only the big-text alert is offered now.
        alerts.style = "plain".into();
    }
}

/// What the local pages read: appearance plus the channel and chat timing.
pub fn page_config(app: &tauri::AppHandle) -> String {
    let runtime = app.state::<Runtime>();
    let mut settings = runtime.settings.lock().expect("settings lock");
    // The files stay out: this is read every two seconds.
    let (alerts, media) = light(&mut settings.look);
    serde_json::json!({
        "channel": settings.twitch,
        "inactivity": settings.prefs.inactivity,
        "arrivals": settings.prefs.arrivals,
        "chat": settings.look.chat,
        "alerts": alerts.alerts,
        "media": media,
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
        // Files change only through set_alert_media; the panel never sends them back.
        look.alerts.images = std::mem::take(&mut settings.look.alerts.images);
        look.alerts.sound_file = std::mem::take(&mut settings.look.alerts.sound_file);
        look.normalize();
        settings.look = look;
        persist(app, &settings)?;
    }
    publish(app);
    Ok(snapshot(app))
}
