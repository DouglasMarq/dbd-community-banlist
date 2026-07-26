use crate::banlist::Banlist;
use crate::history::History;
use crate::lobby::mock::MockLobbyProvider;
use crate::lobby::LobbyState;
use crate::settings::Settings;
use crate::steam::{self, SteamProfile};
use reqwest::Client;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use sysinfo::System;

pub struct AppState {
    pub data_dir: PathBuf,
    pub settings: Mutex<Settings>,
    pub banlist: Mutex<Banlist>,
    pub history: Mutex<History>,
    pub system: Mutex<System>,
    pub http: Client,
    pub mock_provider: MockLobbyProvider,
    pub profile_cache: Mutex<HashMap<String, (Option<SteamProfile>, Instant)>>,
    pub search_cache: Mutex<HashMap<String, (Vec<steam::SearchCandidate>, Instant)>>,
    pub tricky_cache: Mutex<HashMap<String, (Option<crate::tricky::TrickyStats>, Instant)>>,
    pub vanity_cache: Mutex<HashMap<String, (Option<String>, Instant)>>,
    pub lobby: Mutex<LobbyState>,
}

impl AppState {
    pub fn new(data_dir: PathBuf) -> Self {
        Self {
            settings: Mutex::new(Settings::load(&data_dir.join("settings.json"))),
            banlist: Mutex::new(Banlist::load(&data_dir.join("banlist.json"))),
            history: Mutex::new(History::load(&data_dir.join("history.json"))),
            data_dir,
            system: Mutex::new(System::new()),
            http: Client::builder()
                .timeout(Duration::from_secs(10))
                .connect_timeout(Duration::from_secs(5))
                .build()
                .expect("falha ao configurar cliente HTTP"),
            mock_provider: MockLobbyProvider,
            profile_cache: Mutex::new(HashMap::new()),
            search_cache: Mutex::new(HashMap::new()),
            tricky_cache: Mutex::new(HashMap::new()),
            vanity_cache: Mutex::new(HashMap::new()),
            lobby: Mutex::new(LobbyState::default()),
        }
    }

    pub fn settings_path(&self) -> PathBuf {
        self.data_dir.join("settings.json")
    }

    pub fn banlist_path(&self) -> PathBuf {
        self.data_dir.join("banlist.json")
    }

    pub fn history_path(&self) -> PathBuf {
        self.data_dir.join("history.json")
    }

    pub fn evict_expired_caches(&self) {
        self.profile_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|_, (_, at)| at.elapsed() < Duration::from_secs(600));
        self.search_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|_, (_, at)| at.elapsed() < Duration::from_secs(3600));
        self.tricky_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|_, (stats, at)| {
                let ttl = if stats.is_some() { 3600 } else { 600 };
                at.elapsed() < Duration::from_secs(ttl)
            });
        self.vanity_cache
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .retain(|_, (_, at)| at.elapsed() < Duration::from_secs(3600));
    }
}
