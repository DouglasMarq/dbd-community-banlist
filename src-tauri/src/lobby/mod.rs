use crate::tricky::TrickyStats;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Platform {
    Steam,
    Other,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum MatchKind {
    None,
    Exact,
    Possible,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LobbyPlayer {
    pub steam_id: String,
    pub name: String,
    pub platform: Platform,
    pub avatar_url: String,
    pub profile_url: String,
    pub match_kind: MatchKind,
    pub note: String,
    pub match_key: String,
    pub stats: Option<TrickyStats>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct LobbyState {
    pub dbd_running: bool,
    pub provider: String,
    pub provider_detail: String,
    pub players: Vec<LobbyPlayer>,
    pub last_update: u64,
}

impl PartialEq for LobbyState {
    fn eq(&self, other: &Self) -> bool {
        self.dbd_running == other.dbd_running
            && self.provider == other.provider
            && self.provider_detail == other.provider_detail
            && self.players == other.players
    }
}

pub mod mock;
pub mod ocr_provider;
