use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub steam_api_key: String,
    pub steam_session_cookie: String,
    pub mock_mode: bool,
    pub ocr_enabled: bool,
    pub poll_interval_secs: u64,
    pub alert_sound: bool,
    pub language: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            steam_api_key: String::new(),
            steam_session_cookie: String::new(),
            mock_mode: false,
            ocr_enabled: true,
            poll_interval_secs: 3,
            alert_sound: true,
            language: "auto".to_string(),
        }
    }
}

fn backup_path(path: &Path) -> std::path::PathBuf {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".bak");
    path.with_file_name(name)
}

fn temp_path(path: &Path) -> std::path::PathBuf {
    let mut name = path.file_name().map(|n| n.to_os_string()).unwrap_or_default();
    name.push(".tmp");
    path.with_file_name(name)
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        let content = match fs::read_to_string(path) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Self::default(),
            Err(e) => {
                eprintln!("aviso: falha ao ler {}: {e}", path.display());
                return Self::default();
            }
        };
        match serde_json::from_str(&content) {
            Ok(settings) => settings,
            Err(e) => {
                let bak = backup_path(path);
                match fs::copy(path, &bak) {
                    Ok(_) => eprintln!(
                        "aviso: configurações inválidas ({e}); cópia preservada em {}",
                        bak.display()
                    ),
                    Err(copy_err) => eprintln!(
                        "aviso: configurações inválidas ({e}) e falha ao preservar cópia: {copy_err}"
                    ),
                }
                Self::default()
            }
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = temp_path(path);
        fs::write(&tmp, json).map_err(|e| format!("err.settings_save|{e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("err.settings_save|{e}"))
    }

    pub fn sanitized(mut self) -> Self {
        if !matches!(self.language.as_str(), "auto" | "pt" | "en") {
            self.language = "auto".to_string();
        }
        if self.poll_interval_secs < 2 {
            self.poll_interval_secs = 2;
        }
        if self.poll_interval_secs > 300 {
            self.poll_interval_secs = 300;
        }
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_load_roundtrip() {
        let path = std::env::temp_dir().join(format!("settings_test_{}.json", std::process::id()));
        let settings = Settings {
            steam_api_key: "chave".to_string(),
            ..Settings::default()
        };
        settings.save(&path).unwrap();
        let loaded = Settings::load(&path);
        assert_eq!(loaded.steam_api_key, "chave");
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn load_corrupt_preserves_backup() {
        let path =
            std::env::temp_dir().join(format!("settings_corrupt_{}.json", std::process::id()));
        std::fs::write(&path, "não é json").unwrap();
        let loaded = Settings::load(&path);
        assert!(loaded.steam_api_key.is_empty());
        let bak =
            path.with_file_name(format!("settings_corrupt_{}.json.bak", std::process::id()));
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), "não é json");
        std::fs::remove_file(&path).ok();
        std::fs::remove_file(&bak).ok();
    }
}
