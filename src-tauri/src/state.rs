//! Ayarlar: tek JSON dosyası.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub language: String,
    pub theme: String,
    pub start_at_login: bool,
    pub auto_update_check: bool,
    pub last_update_check: u64,
}

impl Default for Settings {
    fn default() -> Self {
        Self { language: "tr".into(), theme: "system".into(), start_at_login: false, auto_update_check: true, last_update_check: 0 }
    }
}

/// Ayar ve yeniden başlatma çıktılarının klasörü.
pub fn data_dir() -> PathBuf {
    let env = |k: &str| std::env::var_os(k).map(PathBuf::from);
    if cfg!(windows) {
        env("APPDATA").map(|p| p.join("PortYoneticisi"))
    } else if cfg!(target_os = "macos") {
        env("HOME").map(|p| p.join("Library/Application Support/PortYoneticisi"))
    } else {
        env("HOME").map(|p| p.join(".config/port-yoneticisi"))
    }
    .unwrap_or_else(|| std::env::temp_dir().join("port-yoneticisi"))
}

pub fn load() -> Settings {
    std::fs::read_to_string(data_dir().join("config.json"))
        .ok()
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

pub fn save(s: &Settings) {
    let dir = data_dir();
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_string_pretty(s) {
        let tmp = dir.join("config.json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(&tmp, dir.join("config.json"));
        }
    }
}
