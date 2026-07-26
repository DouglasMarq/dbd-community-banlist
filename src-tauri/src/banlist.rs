use crate::lobby::Platform;
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BanEntry {
    #[serde(default)]
    pub steam_id: String,
    pub name: String,
    #[serde(default = "default_platform")]
    pub platform: Platform,
    pub avatar_url: String,
    pub note: String,
    pub added_at: u64,
}

fn default_platform() -> Platform {
    Platform::Steam
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Banlist {
    pub entries: Vec<BanEntry>,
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

impl Banlist {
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
            Ok(list) => list,
            Err(e) => {
                let bak = backup_path(path);
                match fs::copy(path, &bak) {
                    Ok(_) => eprintln!(
                        "aviso: banlist inválida ({e}); cópia preservada em {}",
                        bak.display()
                    ),
                    Err(copy_err) => eprintln!(
                        "aviso: banlist inválida ({e}) e falha ao preservar cópia: {copy_err}"
                    ),
                }
                Self::default()
            }
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = temp_path(path);
        fs::write(&tmp, json).map_err(|e| format!("falha ao salvar banlist: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("falha ao salvar banlist: {e}"))
    }

    pub fn find(&self, steam_id: &str) -> Option<&BanEntry> {
        if steam_id.is_empty() {
            return None;
        }
        self.entries.iter().find(|e| e.steam_id == steam_id)
    }

    pub fn find_by_name(&self, name: &str, platform: &Platform) -> Option<&BanEntry> {
        let key = crate::matching::normalize(name);
        self.entries
            .iter()
            .find(|e| &e.platform == platform && crate::matching::normalize(&e.name) == key)
    }

    pub fn add(&mut self, entry: BanEntry) -> bool {
        let exists = if !entry.steam_id.is_empty() {
            self.find(&entry.steam_id).is_some()
        } else {
            self.find_by_name(&entry.name, &entry.platform).is_some()
        };
        if exists {
            return false;
        }
        self.entries.push(entry);
        true
    }

    fn position_of(&self, key: &str, platform: &Platform) -> Option<usize> {
        if !key.is_empty() {
            if let Some(i) = self
                .entries
                .iter()
                .position(|e| !e.steam_id.is_empty() && e.steam_id == key)
            {
                return Some(i);
            }
        }
        self.entries
            .iter()
            .position(|e| e.steam_id.is_empty() && e.name == key && e.platform == *platform)
    }

    pub fn remove(&mut self, key: &str, platform: &Platform) -> bool {
        match self.position_of(key, platform) {
            Some(i) => {
                self.entries.remove(i);
                true
            }
            None => false,
        }
    }

    pub fn set_note(&mut self, key: &str, platform: &Platform, note: &str) -> bool {
        match self.position_of(key, platform) {
            Some(i) => {
                self.entries[i].note = note.to_string();
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, name: &str) -> BanEntry {
        entry_full(id, name, Platform::Steam)
    }

    fn entry_full(id: &str, name: &str, platform: Platform) -> BanEntry {
        BanEntry {
            steam_id: id.to_string(),
            name: name.to_string(),
            platform,
            avatar_url: String::new(),
            note: String::new(),
            added_at: 0,
        }
    }

    #[test]
    fn add_remove_contains() {
        let mut list = Banlist::default();
        assert!(list.add(entry("76561198000000001", "Jogador")));
        assert!(!list.add(entry("76561198000000001", "Outro Nome")));
        assert!(list.find("76561198000000001").is_some());
        assert!(list.remove("76561198000000001", &Platform::Steam));
        assert!(list.find("76561198000000001").is_none());
    }

    #[test]
    fn dedup_by_name_platform() {
        let mut list = Banlist::default();
        assert!(list.add(entry("", "GlobinhoPlayer")));
        assert!(!list.add(entry("", "globinhoplayer")), "dedup case-insensitive");
        assert!(list.add(entry_full("", "GlobinhoPlayer", Platform::Other)));
    }

    #[test]
    fn dedup_normalizes_accents() {
        let mut list = Banlist::default();
        assert!(list.add(entry("", "João")));
        assert!(
            !list.add(entry("", "JOÃO")),
            "dedup pela normalização do matching (acentos/caso)"
        );
    }

    #[test]
    fn remove_targets_a_single_entry() {
        let mut list = Banlist::default();
        assert!(list.add(entry("76561198000000001", "MesmoNome")));
        assert!(list.add(entry_full("", "MesmoNome", Platform::Other)));
        assert_eq!(list.entries.len(), 2);

        assert!(list.remove("76561198000000001", &Platform::Steam));
        assert_eq!(list.entries.len(), 1);
        assert!(list.entries[0].steam_id.is_empty());

        assert!(list.add(entry("76561198000000002", "MesmoNome")));
        assert!(list.remove("MesmoNome", &Platform::Other));
        assert_eq!(list.entries.len(), 1);
        assert_eq!(list.entries[0].steam_id, "76561198000000002");

        assert!(!list.remove("inexistente", &Platform::Steam));
    }

    #[test]
    fn set_note_targets_a_single_entry() {
        let mut list = Banlist::default();
        list.add(entry("76561198000000001", "MesmoNome"));
        list.add(entry_full("", "MesmoNome", Platform::Other));

        assert!(list.set_note("76561198000000001", &Platform::Steam, "nota steam"));
        assert_eq!(list.entries[0].note, "nota steam");
        assert_eq!(list.entries[1].note, "");

        assert!(list.set_note("MesmoNome", &Platform::Other, "nota globinho"));
        assert_eq!(list.entries[1].note, "nota globinho");
        assert_eq!(list.entries[0].note, "nota steam");

        assert!(!list.set_note("ninguém", &Platform::Steam, "x"));
    }

    #[test]
    fn save_load_roundtrip() {
        let path = std::env::temp_dir().join(format!("banlist_test_{}.json", std::process::id()));
        let mut list = Banlist::default();
        list.add(entry("76561198000000001", "Jogador"));
        list.save(&path).unwrap();
        let loaded = Banlist::load(&path);
        assert_eq!(loaded.entries, list.entries);
        let tmp = path.with_file_name(format!("banlist_test_{}.json.tmp", std::process::id()));
        assert!(!tmp.exists());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn load_corrupt_preserves_backup() {
        let path = std::env::temp_dir().join(format!("banlist_corrupt_{}.json", std::process::id()));
        std::fs::write(&path, "{ não é json").unwrap();
        let loaded = Banlist::load(&path);
        assert!(loaded.entries.is_empty());
        let bak = path.with_file_name(format!("banlist_corrupt_{}.json.bak", std::process::id()));
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), "{ não é json");
        std::fs::remove_file(&path).ok();
        std::fs::remove_file(&bak).ok();
    }
}
