//! Checks the GitHub releases for a newer version and installs it in place.

use serde::Serialize;
#[cfg(windows)]
use std::io::Read;

const REPO: &str = "Pdroinho/enquadrae";
const AGENT: &str = concat!("enquadrae/", env!("CARGO_PKG_VERSION"));

#[derive(Serialize, Clone)]
pub struct Update {
    version: String,
}

fn parts(v: &str) -> Vec<u64> {
    v.trim_start_matches('v').split('.').map(|p| p.parse().unwrap_or(0)).collect()
}

fn is_newer(remote: &str, local: &str) -> bool {
    parts(remote) > parts(local)
}

/// Reads the latest release from the redirect of github.com/.../releases/latest.
/// Unlike the REST API, this has no 60-requests-per-hour limit per IP.
fn latest() -> Result<Option<String>, String> {
    let url = format!("https://github.com/{REPO}/releases/latest");
    let reply = ureq::AgentBuilder::new()
        .redirects(0)
        .build()
        .head(&url)
        .set("User-Agent", AGENT)
        .call()
        .map_err(|e| e.to_string())?;
    let location = reply.header("location").unwrap_or_default();
    let version = location
        .rsplit_once("/releases/tag/")
        .map(|(_, tag)| tag.trim_start_matches('v').to_string())
        .filter(|v| !v.is_empty() && v.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .ok_or("Não consegui ler a versão mais nova.")?;
    Ok(is_newer(&version, env!("CARGO_PKG_VERSION")).then_some(version))
}

#[tauri::command]
pub async fn check_update() -> Result<Option<Update>, String> {
    tauri::async_runtime::spawn_blocking(|| latest().map(|v| v.map(|version| Update { version })))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(windows)]
fn download(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let mut body = Vec::new();
    ureq::get(url)
        .set("User-Agent", AGENT)
        .call()
        .map_err(|e| e.to_string())?
        .into_reader()
        .take(limit)
        .read_to_end(&mut body)
        .map_err(|e| e.to_string())?;
    Ok(body)
}

#[cfg(windows)]
fn fetch_installer() -> Result<std::path::PathBuf, String> {
    use sha2::{Digest, Sha256};
    let version = latest()?.ok_or("Você já está na versão mais nova.")?;
    let name = format!("enquadrae-{version}-windows-x64-setup.exe");
    let base = format!("https://github.com/{REPO}/releases/download/v{version}/{name}");
    let sum = String::from_utf8(download(&format!("{base}.sha256"), 4096)?).map_err(|e| e.to_string())?;
    let expected = sum.split_whitespace().next().unwrap_or("").to_lowercase();
    let installer = download(&base, 200 * 1024 * 1024)?;
    let actual: String = Sha256::digest(&installer).iter().map(|b| format!("{b:02x}")).collect();
    if expected.len() != 64 || actual != expected {
        return Err("O download veio corrompido. Tente de novo.".into());
    }
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, installer).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Downloads the new installer, checks its SHA-256, then quits so it can replace
/// the app silently and open the new version when it finishes.
#[tauri::command]
pub async fn install_update(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let installer = tauri::async_runtime::spawn_blocking(fetch_installer)
            .await
            .map_err(|e| e.to_string())??;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let script = format!(
            "Start-Sleep 1; Start-Process -Wait -FilePath '{0}' -ArgumentList '/S'; Remove-Item -LiteralPath '{0}'; Start-Process -FilePath '{1}'",
            installer.display().to_string().replace('\'', "''"),
            exe.display().to_string().replace('\'', "''"),
        );
        std::process::Command::new("powershell")
            .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
            .creation_flags(0x0800_0000)
            .spawn()
            .map_err(|e| e.to_string())?;
        app.exit(0);
        Ok(())
    }
    #[cfg(not(windows))]
    {
        let _ = app;
        open::that(format!("https://github.com/{REPO}/releases/latest")).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn compares_versions() {
        assert!(super::is_newer("2.6.2", "2.6.1"));
        assert!(super::is_newer("2.10.0", "2.9.9"));
        assert!(!super::is_newer("2.6.1", "2.6.1"));
        assert!(!super::is_newer("2.5.9", "2.6.0"));
    }
}

#[cfg(test)]
mod online {
    #[test]
    #[ignore = "precisa de internet"]
    fn reads_latest_from_github() {
        assert!(super::latest().is_ok(), "{:?}", super::latest());
    }
}
