use super::{LobbyPlayer, MatchKind, Platform};

const POOL: &[(&str, &str, Platform)] = &[
    ("76561198000000011", "Ace Main", Platform::Steam),
    ("76561198000000022", "Meg Thomas BR", Platform::Steam),
    ("", "xX_ConsolePlayer_Xx", Platform::Other),
    ("76561198000000044", "Dwight Armário", Platform::Steam),
    ("", "XboxGamer2024", Platform::Other),
    ("76561198000000066", "Jake Park", Platform::Steam),
    ("76561198000000077", "ToxicKiller_99", Platform::Steam),
    ("", "EpicNoob23", Platform::Other),
    ("76561198000000099", "Nurse Player", Platform::Steam),
];

pub struct MockLobbyProvider;

impl MockLobbyProvider {
    fn players_at(epoch: u64) -> Vec<LobbyPlayer> {
        let cycle = epoch / 45;
        let n = POOL.len() as u64;
        let start = (cycle % n) as usize;

        (0..5)
            .map(|i| {
                let (id, name, platform) = &POOL[(start + i) % POOL.len()];
                LobbyPlayer {
                    steam_id: id.to_string(),
                    name: name.to_string(),
                    platform: platform.clone(),
                    avatar_url: String::new(),
                    profile_url: if id.is_empty() {
                        String::new()
                    } else {
                        format!("https://steamcommunity.com/profiles/{id}")
                    },
                    match_kind: MatchKind::None,
                    note: String::new(),
                    match_key: String::new(),
                    stats: None,
                }
            })
            .collect()
    }

    pub fn players(&self) -> Vec<LobbyPlayer> {
        let epoch = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        Self::players_at(epoch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lobby_has_five_players() {
        assert_eq!(MockLobbyProvider.players().len(), 5);
    }

    #[test]
    fn mix_of_platforms_in_pool() {
        assert!(POOL.iter().any(|(_, _, p)| *p == Platform::Steam));
        assert!(POOL.iter().any(|(_, _, p)| *p == Platform::Other));
    }

    #[test]
    fn composition_is_deterministic() {
        assert_eq!(
            MockLobbyProvider::players_at(1_700_000_000),
            MockLobbyProvider::players_at(1_700_000_000)
        );
    }
}
