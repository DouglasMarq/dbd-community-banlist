use crate::lobby::{LobbyPlayer, Platform};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

const SESSION_GAP_SECS: u64 = 120;

const MAX_MATCHES: usize = 200;
const MAX_AGE_SECS: u64 = 30 * 24 * 3600;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct HistoryPlayer {
    #[serde(default)]
    pub steam_id: String,
    pub name: String,
    #[serde(default = "default_platform")]
    pub platform: Platform,
    #[serde(default)]
    pub avatar_url: String,
    pub first_seen: u64,
    pub last_seen: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MatchRecord {
    pub started_at: u64,
    pub last_seen: u64,
    pub players: Vec<HistoryPlayer>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct History {
    pub matches: Vec<MatchRecord>,
}

fn default_platform() -> Platform {
    Platform::Steam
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

impl History {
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
            Ok(history) => history,
            Err(e) => {
                let bak = backup_path(path);
                match fs::copy(path, &bak) {
                    Ok(_) => eprintln!(
                        "aviso: histórico inválido ({e}); cópia preservada em {}",
                        bak.display()
                    ),
                    Err(copy_err) => eprintln!(
                        "aviso: histórico inválido ({e}) e falha ao preservar cópia: {copy_err}"
                    ),
                }
                Self::default()
            }
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let json = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = temp_path(path);
        fs::write(&tmp, json).map_err(|e| format!("falha ao salvar histórico: {e}"))?;
        fs::rename(&tmp, path).map_err(|e| format!("falha ao salvar histórico: {e}"))
    }

    pub fn record(&mut self, players: &[LobbyPlayer], now: u64) -> bool {
        if players.is_empty() {
            return false;
        }
        let mut changed = false;

        let session_open = self
            .matches
            .first()
            .map(|m| now.saturating_sub(m.last_seen) <= SESSION_GAP_SECS)
            .unwrap_or(false);
        if !session_open {
            self.matches.insert(
                0,
                MatchRecord {
                    started_at: now,
                    last_seen: now,
                    players: Vec::new(),
                },
            );
            changed = true;
        }
        let current = &mut self.matches[0];
        current.last_seen = now;

        for p in players {
            let norm = crate::matching::normalize(&p.name);
            let idx = current.players.iter().position(|hp| {
                if !p.steam_id.is_empty() && !hp.steam_id.is_empty() {
                    hp.steam_id == p.steam_id
                } else {
                    hp.platform == p.platform && crate::matching::normalize(&hp.name) == norm
                }
            });
            match idx {
                Some(i) => {
                    let hp = &mut current.players[i];
                    hp.last_seen = now;
                    if hp.steam_id.is_empty() && !p.steam_id.is_empty() {
                        hp.steam_id = p.steam_id.clone();
                        hp.name = p.name.clone();
                        changed = true;
                    } else if !hp.steam_id.is_empty() && hp.name != p.name {
                        hp.name = p.name.clone();
                        changed = true;
                    }
                    if hp.avatar_url.is_empty() && !p.avatar_url.is_empty() {
                        hp.avatar_url = p.avatar_url.clone();
                        changed = true;
                    }
                }
                None => {
                    current.players.push(HistoryPlayer {
                        steam_id: p.steam_id.clone(),
                        name: p.name.clone(),
                        platform: p.platform.clone(),
                        avatar_url: p.avatar_url.clone(),
                        first_seen: now,
                        last_seen: now,
                    });
                    changed = true;
                }
            }
        }

        changed |= self.enforce_retention(now);
        changed
    }

    fn enforce_retention(&mut self, now: u64) -> bool {
        let before = self.matches.len();
        self.matches
            .retain(|m| now.saturating_sub(m.started_at) <= MAX_AGE_SECS);
        self.matches.truncate(MAX_MATCHES);
        self.matches.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lobby::MatchKind;

    fn lp(name: &str, platform: Platform, steam_id: &str) -> LobbyPlayer {
        LobbyPlayer {
            steam_id: steam_id.to_string(),
            name: name.to_string(),
            platform,
            avatar_url: String::new(),
            profile_url: String::new(),
            match_kind: MatchKind::None,
            note: String::new(),
            match_key: String::new(),
            stats: None,
        }
    }

    #[test]
    fn merges_ticks_within_gap_into_same_session() {
        let mut h = History::default();
        let players = vec![lp("IDPBBRISA", Platform::Steam, "")];
        assert!(h.record(&players, 1000));
        assert!(!h.record(&players, 1000 + SESSION_GAP_SECS));
        assert_eq!(h.matches.len(), 1);
        assert_eq!(h.matches[0].players.len(), 1);
        assert_eq!(h.matches[0].last_seen, 1000 + SESSION_GAP_SECS);
    }

    #[test]
    fn gap_beyond_limit_starts_new_session() {
        let mut h = History::default();
        let players = vec![lp("IDPBBRISA", Platform::Steam, "")];
        h.record(&players, 1000);
        assert!(h.record(&players, 1000 + SESSION_GAP_SECS + 1));
        assert_eq!(h.matches.len(), 2);
        assert_eq!(h.matches[0].started_at, 1000 + SESSION_GAP_SECS + 1);
        assert_eq!(h.matches[1].started_at, 1000);
    }

    #[test]
    fn player_who_dodges_stays_recorded() {
        let mut h = History::default();
        h.record(
            &[
                lp("DODGER", Platform::Steam, ""),
                lp("STAYER", Platform::Steam, ""),
            ],
            1000,
        );
        h.record(&[lp("STAYER", Platform::Steam, "")], 1010);
        assert_eq!(h.matches.len(), 1);
        assert_eq!(h.matches[0].players.len(), 2);
    }

    #[test]
    fn steam_id_upgrade_keeps_single_entry() {
        let mut h = History::default();
        h.record(&[lp("IDP3BRlSA", Platform::Steam, "")], 1000);
        assert!(h.record(
            &[lp("IDPBBRISA", Platform::Steam, "76561198000000001")],
            1005
        ));
        let hp = &h.matches[0].players[0];
        assert_eq!(h.matches[0].players.len(), 1, "upgrade não duplica entrada");
        assert_eq!(hp.steam_id, "76561198000000001");
        assert_eq!(hp.name, "IDPBBRISA", "nome do perfil substitui leitura de OCR");
    }

    #[test]
    fn ocr_name_variants_dont_duplicate_or_trigger_saves() {
        let mut h = History::default();
        h.record(&[lp("IDP3BRlSA", Platform::Steam, "")], 1000);
        assert!(!h.record(&[lp("IDPBBRISA", Platform::Steam, "")], 1005));
        assert_eq!(h.matches[0].players.len(), 1);
    }

    #[test]
    fn same_name_other_platform_is_another_player() {
        let mut h = History::default();
        h.record(
            &[
                lp("NICK", Platform::Steam, ""),
                lp("NICK", Platform::Other, ""),
            ],
            1000,
        );
        assert_eq!(h.matches[0].players.len(), 2);
    }

    #[test]
    fn retention_caps_count_and_age() {
        let mut h = History::default();
        let players = vec![lp("JOGADOR", Platform::Steam, "")];
        for i in 0..(MAX_MATCHES + 10) {
            h.record(&players, 1_000_000 + i as u64 * (SESSION_GAP_SECS + 10));
        }
        assert_eq!(h.matches.len(), MAX_MATCHES);

        let mut old = History::default();
        old.record(&players, 1_000);
        old.record(&players, 1_000 + MAX_AGE_SECS + SESSION_GAP_SECS + 10);
        assert_eq!(old.matches.len(), 1);
        assert!(old.matches[0].started_at > 1_000);
    }

    #[test]
    fn empty_tick_records_nothing() {
        let mut h = History::default();
        assert!(!h.record(&[], 1000));
        assert!(h.matches.is_empty());
    }

    #[test]
    fn save_load_roundtrip() {
        let path = std::env::temp_dir().join(format!("history_test_{}.json", std::process::id()));
        let mut h = History::default();
        h.record(&[lp("JOGADOR", Platform::Steam, "")], 1000);
        h.save(&path).unwrap();
        let loaded = History::load(&path);
        assert_eq!(loaded.matches, h.matches);
        let tmp = path.with_file_name(format!("history_test_{}.json.tmp", std::process::id()));
        assert!(!tmp.exists());
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn load_corrupt_preserves_backup() {
        let path = std::env::temp_dir().join(format!("history_corrupt_{}.json", std::process::id()));
        std::fs::write(&path, "{ não é json").unwrap();
        let loaded = History::load(&path);
        assert!(loaded.matches.is_empty());
        let bak = path.with_file_name(format!("history_corrupt_{}.json.bak", std::process::id()));
        assert_eq!(std::fs::read_to_string(&bak).unwrap(), "{ não é json");
        std::fs::remove_file(&path).ok();
        std::fs::remove_file(&bak).ok();
    }
}
