mod banlist;
pub mod capture;
mod history;
mod lobby;
mod matching;
mod ocr;
mod process;
mod roster;
mod settings;
mod state;
mod steam;
mod tricky;

use banlist::{BanEntry, Banlist};
use lobby::{LobbyPlayer, LobbyState, MatchKind, Platform};
use serde::Serialize;
use settings::Settings;
use state::AppState;
use steam::SteamProfile;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tauri::{AppHandle, Emitter, Manager, State};

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}


#[tauri::command]
fn get_lobby_state(state: State<AppState>) -> LobbyState {
    let lobby = state.lobby.lock().unwrap_or_else(|e| e.into_inner());
    lobby.clone()
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Settings {
    let settings = state.settings.lock().unwrap_or_else(|e| e.into_inner());
    settings.clone()
}

#[tauri::command]
fn save_settings(state: State<AppState>, settings: Settings) -> Result<(), String> {
    let settings = settings.sanitized();
    settings.save(&state.settings_path())?;
    *state.settings.lock().unwrap_or_else(|e| e.into_inner()) = settings;
    Ok(())
}

#[tauri::command]
fn banlist_list(state: State<AppState>) -> Vec<BanEntry> {
    let banlist = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
    banlist.entries.clone()
}

#[tauri::command]
async fn resolve_steam_profile(
    state: State<'_, AppState>,
    input: String,
) -> Result<SteamProfile, String> {
    let key = {
        let s = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        s.steam_api_key.clone()
    };
    let parsed = steam::parse_input(&input)?;

    if key.is_empty() {
        return steam::resolve_profile_xml(&state.http, &parsed).await;
    }

    let id = match &parsed {
        steam::SteamIdInput::Id(id) => id.clone(),
        steam::SteamIdInput::Vanity(v) => {
            steam::resolve_vanity(&state.http, &key, v).await?
        }
    };

    let profiles = steam::get_summaries(&state.http, &key, &[id]).await?;
    match profiles.into_iter().next() {
        Some(p) => Ok(p),
        None => steam::resolve_profile_xml(&state.http, &parsed).await,
    }
}

#[tauri::command]
fn banlist_add(
    app: AppHandle,
    steam_id: String,
    name: String,
    platform: Platform,
    avatar_url: String,
    note: String,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let added = {
        let mut list = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
        let mut working = list.clone();
        let added = working.add(BanEntry {
            steam_id,
            name,
            platform,
            avatar_url,
            note,
            added_at: now_secs(),
        });
        if added {
            working.save(&state.banlist_path())?;
            *list = working;
        }
        added
    };
    if !added {
        return Err("Jogador já está na banlist".into());
    }
    emit_lobby_flags(&app);
    Ok(())
}

#[tauri::command]
fn banlist_remove(app: AppHandle, key: String, platform: Platform) -> Result<(), String> {
    let state = app.state::<AppState>();
    let removed = {
        let mut list = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
        let mut working = list.clone();
        let removed = working.remove(&key, &platform);
        if removed {
            working.save(&state.banlist_path())?;
            *list = working;
        }
        removed
    };
    if !removed {
        return Err("Jogador não encontrado na banlist".into());
    }
    emit_lobby_flags(&app);
    Ok(())
}

#[tauri::command]
fn banlist_update_note(
    app: AppHandle,
    key: String,
    platform: Platform,
    note: String,
) -> Result<(), String> {
    let state = app.state::<AppState>();
    let updated = {
        let mut list = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
        let mut working = list.clone();
        let updated = working.set_note(&key, &platform, &note);
        if updated {
            working.save(&state.banlist_path())?;
            *list = working;
        }
        updated
    };
    if !updated {
        return Err("Jogador não encontrado na banlist".into());
    }
    emit_lobby_flags(&app);
    Ok(())
}


#[derive(Clone, Debug, Serialize)]
struct HistoryPlayerView {
    steam_id: String,
    name: String,
    platform: Platform,
    avatar_url: String,
    first_seen: u64,
    last_seen: u64,
    match_kind: MatchKind,
    note: String,
}

#[derive(Clone, Debug, Serialize)]
struct HistoryMatchView {
    started_at: u64,
    last_seen: u64,
    players: Vec<HistoryPlayerView>,
}

#[tauri::command]
fn history_list(state: State<AppState>) -> Vec<HistoryMatchView> {
    let history = state.history.lock().unwrap_or_else(|e| e.into_inner());
    let banlist = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
    history
        .matches
        .iter()
        .map(|m| {
            let players = m
                .players
                .iter()
                .map(|p| {
                    let lp = LobbyPlayer {
                        steam_id: p.steam_id.clone(),
                        name: p.name.clone(),
                        platform: p.platform.clone(),
                        avatar_url: String::new(),
                        profile_url: String::new(),
                        match_kind: MatchKind::None,
                        note: String::new(),
                        match_key: String::new(),
                        stats: None,
                    };
                    let (kind, note) = matching::classify(&lp, &banlist);
                    HistoryPlayerView {
                        steam_id: p.steam_id.clone(),
                        name: p.name.clone(),
                        platform: p.platform.clone(),
                        avatar_url: p.avatar_url.clone(),
                        first_seen: p.first_seen,
                        last_seen: p.last_seen,
                        match_kind: kind,
                        note: note.unwrap_or_default(),
                    }
                })
                .collect();
            HistoryMatchView {
                started_at: m.started_at,
                last_seen: m.last_seen,
                players,
            }
        })
        .collect()
}

#[tauri::command]
fn history_clear(state: State<AppState>) -> Result<(), String> {
    let mut history = state.history.lock().unwrap_or_else(|e| e.into_inner());
    history.matches.clear();
    history.save(&state.history_path())
}


fn emit_lobby_flags(app: &AppHandle) {
    let state = app.state::<AppState>();
    let mut lobby = state.lobby.lock().unwrap_or_else(|e| e.into_inner());
    let banlist = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
    classify_players(&mut lobby.players, &banlist);
    app.emit("lobby-update", lobby.clone()).ok();
}

fn platform_str(platform: &Platform) -> &'static str {
    match platform {
        Platform::Steam => "steam",
        Platform::Other => "other",
    }
}

fn classify_players(players: &mut [LobbyPlayer], banlist: &Banlist) {
    for p in players.iter_mut() {
        let (kind, note) = matching::classify(p, banlist);
        p.match_kind = kind;
        p.note = note.unwrap_or_default();
        p.match_key = format!(
            "{}|{}",
            matching::normalize(&p.name),
            platform_str(&p.platform)
        );
    }
}

async fn compute_lobby(app: &AppHandle) -> LobbyState {
    let state = app.state::<AppState>();

    let app_handle = app.clone();
    let pid = tokio::task::spawn_blocking(move || {
        let state = app_handle.state::<AppState>();
        let mut sys = state.system.lock().unwrap_or_else(|e| e.into_inner());
        process::dbd_pid(&mut sys)
    })
    .await
    .unwrap_or(None);

    let Some(pid) = pid else {
        return LobbyState {
            dbd_running: false,
            provider: "none".to_string(),
            provider_detail: String::new(),
            players: vec![],
            last_update: now_secs(),
        };
    };

    let (ocr_enabled, mock_mode, cookie, api_key) = {
        let s = state.settings.lock().unwrap_or_else(|e| e.into_inner());
        (
            s.ocr_enabled,
            s.mock_mode,
            s.steam_session_cookie.clone(),
            s.steam_api_key.clone(),
        )
    };

    let (provider, provider_detail, mut players) = if ocr_enabled {
        roster::refresh_legendary_cache(&state.http, &state.data_dir).await;

        let data_dir = state.data_dir.clone();
        let result = tokio::task::spawn_blocking(move || {
            lobby::ocr_provider::scan(pid.as_u32(), &data_dir)
        })
        .await;

        match result {
            Ok(Ok(players)) => ("ocr".to_string(), String::new(), players),
            Ok(Err(e)) => ("ocr".to_string(), e, vec![]),
            Err(e) => ("ocr".to_string(), format!("falha na tarefa de OCR: {e}"), vec![]),
        }
    } else if mock_mode {
        (
            "mock".to_string(),
            String::new(),
            state.mock_provider.players(),
        )
    } else {
        ("none".to_string(), String::new(), vec![])
    };

    if let Some((own_id, own_name)) = steam::current_steam_user() {
        let own_key = matching::normalize(&own_name);
        players.retain(|p| {
            let id_match =
                !own_id.is_empty() && !p.steam_id.is_empty() && p.steam_id == own_id;
            let name_match = !own_key.is_empty() && matching::normalize(&p.name) == own_key;
            !id_match && !name_match
        });
    }

    resolve_lobby_steam_ids(app, &mut players, &cookie, &api_key).await;

    if provider == "ocr" {
        enrich_tricky_stats(app, &mut players).await;
    }

    refresh_banlist_names(app, &api_key).await;

    {
        let banlist = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
        classify_players(&mut players, &banlist);
    }

    LobbyState {
        dbd_running: true,
        provider,
        provider_detail,
        players,
        last_update: now_secs(),
    }
}

async fn resolve_lobby_steam_ids(
    app: &AppHandle,
    players: &mut [LobbyPlayer],
    cookie: &str,
    api_key: &str,
) {
    let state = app.state::<AppState>();
    let mut requests_left = 2usize;

    for player in players.iter_mut() {
        if player.platform != Platform::Steam || !player.steam_id.is_empty() {
            continue;
        }
        let name_key = matching::normalize(&player.name);
        if name_key.is_empty() {
            continue;
        }

        for guess in vanity_guesses(&player.name) {
            let cached = {
                let cache = state.vanity_cache.lock().unwrap_or_else(|e| e.into_inner());
                cache
                    .get(&guess)
                    .filter(|(_, at)| at.elapsed() < Duration::from_secs(3600))
                    .map(|(id, _)| id.clone())
            };
            let resolved = match cached {
                Some(id) => id,
                None => {
                    if requests_left == 0 {
                        continue;
                    }
                    requests_left -= 1;
                    let result = steam::resolve_profile_xml(
                        &state.http,
                        &steam::SteamIdInput::Vanity(guess.clone()),
                    )
                    .await
                    .ok()
                    .filter(|p| matching::normalize(&p.name) == name_key)
                    .map(|p| p.steam_id);
                    state
                        .vanity_cache
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(guess.clone(), (result.clone(), Instant::now()));
                    result
                }
            };

            if let Some(id) = resolved {
                player.steam_id = id.clone();
                player.profile_url = format!("https://steamcommunity.com/profiles/{id}");
                break;
            }
        }

        if !player.steam_id.is_empty() {
            continue;
        }

        if cookie.is_empty() {
            continue;
        }
        let candidates = {
            let cache = state.search_cache.lock().unwrap_or_else(|e| e.into_inner());
            cache
                .get(&name_key)
                .filter(|(_, at)| at.elapsed() < Duration::from_secs(3600))
                .map(|(c, _)| c.clone())
        };
        let candidates = match candidates {
            Some(c) => c,
            None => {
                if requests_left == 0 {
                    continue;
                }
                requests_left -= 1;
                let fetched = steam::search_users(&state.http, cookie, &player.name)
                    .await
                    .unwrap_or_default();
                state
                    .search_cache
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(name_key.clone(), (fetched.clone(), Instant::now()));
                fetched
            }
        };

        let Some(candidate) = candidates
            .iter()
            .find(|c| matching::normalize(&c.name) == name_key)
        else {
            continue;
        };

        let mut resolved_id = candidate.steam_id.clone();
        if resolved_id.is_empty() && !candidate.vanity.is_empty() {
            resolved_id = resolve_vanity_any(&state, &candidate.vanity, api_key)
                .await
                .unwrap_or_default();
        }
        if resolved_id.is_empty() {
            continue;
        }

        player.steam_id = resolved_id;
        player.name = candidate.name.clone();
        player.profile_url = candidate.profile_url.clone();
    }

    let ttl = Duration::from_secs(600);
    let mut ids_to_fetch: Vec<String> = Vec::new();
    {
        let cache = state.profile_cache.lock().unwrap_or_else(|e| e.into_inner());
        for p in players.iter_mut() {
            if p.steam_id.is_empty() || !p.avatar_url.is_empty() {
                continue;
            }
            match cache.get(&p.steam_id).filter(|(_, at)| at.elapsed() < ttl) {
                Some((Some(profile), _)) => {
                    p.avatar_url = profile.avatar_url.clone();
                    p.profile_url = profile.profile_url.clone();
                }
                Some((None, _)) => {}
                None => ids_to_fetch.push(p.steam_id.clone()),
            }
        }
    }
    if api_key.is_empty() || ids_to_fetch.is_empty() {
        return;
    }
    if let Ok(profiles) = steam::get_summaries(&state.http, api_key, &ids_to_fetch).await {
        let mut cache = state.profile_cache.lock().unwrap_or_else(|e| e.into_inner());
        for profile in &profiles {
            if let Some(p) = players
                .iter_mut()
                .find(|p| p.steam_id == profile.steam_id)
            {
                p.avatar_url = profile.avatar_url.clone();
                p.profile_url = profile.profile_url.clone();
            }
            cache.insert(profile.steam_id.clone(), (Some(profile.clone()), Instant::now()));
        }
        for id in ids_to_fetch
            .iter()
            .filter(|id| !profiles.iter().any(|p| &p.steam_id == *id))
        {
            cache.insert(id.clone(), (None, Instant::now()));
        }
    }
}

fn vanity_guesses(name: &str) -> Vec<String> {
    let compatible = |s: &str| {
        !s.is_empty()
            && s.len() >= 2
            && s
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')
    };
    let mut out = Vec::new();
    let trimmed = name.trim();
    if compatible(trimmed) {
        out.push(trimmed.to_string());
    }
    let underscored = trimmed.replace(' ', "_");
    if underscored != trimmed && compatible(&underscored) {
        out.push(underscored);
    }
    out
}

async fn resolve_vanity_any(
    state: &AppState,
    vanity: &str,
    api_key: &str,
) -> Result<String, String> {
    if !api_key.is_empty() {
        return steam::resolve_vanity(&state.http, api_key, vanity).await;
    }
    let profile =
        steam::resolve_profile_xml(&state.http, &steam::SteamIdInput::Vanity(vanity.to_string()))
            .await?;
    Ok(profile.steam_id)
}

async fn enrich_tricky_stats(app: &AppHandle, players: &mut [LobbyPlayer]) {
    let state = app.state::<AppState>();
    let mut requests_left = 2usize;

    for player in players.iter_mut() {
        if player.steam_id.is_empty() || player.stats.is_some() {
            continue;
        }

        let cached = {
            let cache = state.tricky_cache.lock().unwrap_or_else(|e| e.into_inner());
            let id = player.steam_id.clone();
            let ttl_hit = Duration::from_secs(3600);
            let ttl_miss = Duration::from_secs(600);
            cache.get(&id).and_then(|(stats, at)| {
                let ttl = if stats.is_some() { ttl_hit } else { ttl_miss };
                if at.elapsed() < ttl {
                    Some(stats.clone())
                } else {
                    None
                }
            })
        };

        let stats = match cached {
            Some(s) => s,
            None => {
                if requests_left == 0 {
                    continue;
                }
                requests_left -= 1;
                let fetched = tricky::get_player_stats(&state.http, &player.steam_id)
                    .await
                    .unwrap_or(None);
                state
                    .tricky_cache
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(player.steam_id.clone(), (fetched.clone(), Instant::now()));
                fetched
            }
        };

        player.stats = stats;
    }
}

async fn refresh_banlist_names(app: &AppHandle, api_key: &str) {
    if api_key.is_empty() {
        return;
    }
    let state = app.state::<AppState>();

    let to_fetch: Vec<String> = {
        let banlist = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
        let cache = state.profile_cache.lock().unwrap_or_else(|e| e.into_inner());
        banlist
            .entries
            .iter()
            .filter(|e| !e.steam_id.is_empty())
            .filter(|e| {
                cache
                    .get(&e.steam_id)
                    .map(|(_, at)| at.elapsed() >= Duration::from_secs(600))
                    .unwrap_or(true)
            })
            .map(|e| e.steam_id.clone())
            .collect()
    };
    if to_fetch.is_empty() {
        return;
    }

    let Ok(profiles) = steam::get_summaries(&state.http, api_key, &to_fetch).await else {
        return;
    };

    let mut changed = false;
    {
        let mut banlist = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
        let mut cache = state.profile_cache.lock().unwrap_or_else(|e| e.into_inner());
        for profile in &profiles {
            if let Some(entry) = banlist
                .entries
                .iter_mut()
                .find(|e| e.steam_id == profile.steam_id)
            {
                if entry.name != profile.name || entry.avatar_url != profile.avatar_url {
                    entry.name = profile.name.clone();
                    entry.avatar_url = profile.avatar_url.clone();
                    changed = true;
                }
            }
            cache.insert(profile.steam_id.clone(), (Some(profile.clone()), Instant::now()));
        }
        for id in to_fetch
            .iter()
            .filter(|id| !profiles.iter().any(|p| &p.steam_id == *id))
        {
            cache.insert(id.clone(), (None, Instant::now()));
        }
        if changed {
            banlist.save(&state.banlist_path()).ok();
        }
    }
}

async fn watch_lobby(app: AppHandle) {
    let mut first = true;
    let mut tick = 0u32;
    loop {
        let interval = {
            let state = app.state::<AppState>();
            let settings = state.settings.lock().unwrap_or_else(|e| e.into_inner());
            settings.poll_interval_secs.max(2)
        };

        let mut lobby = compute_lobby(&app).await;

        let changed = {
            let state = app.state::<AppState>();
            let mut current = state.lobby.lock().unwrap_or_else(|e| e.into_inner());
            let banlist = state.banlist.lock().unwrap_or_else(|e| e.into_inner());
            classify_players(&mut lobby.players, &banlist);
            let changed = *current != lobby;
            *current = lobby.clone();
            changed
        };

        if lobby.provider == "ocr" && !lobby.players.is_empty() {
            let state = app.state::<AppState>();
            let mut history = state.history.lock().unwrap_or_else(|e| e.into_inner());
            if history.record(&lobby.players, now_secs()) {
                history.save(&state.history_path()).ok();
            }
        }

        if changed || first {
            app.emit("lobby-update", &lobby).ok();
        }
        first = false;

        tick += 1;
        if tick % 20 == 0 {
            app.state::<AppState>().evict_expired_caches();
        }

        tokio::time::sleep(Duration::from_secs(interval)).await;
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .expect("falha ao resolver app_data_dir");
            std::fs::create_dir_all(&data_dir).ok();
            app.manage(AppState::new(data_dir));

            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                watch_lobby(handle).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_lobby_state,
            get_settings,
            save_settings,
            resolve_steam_profile,
            banlist_list,
            banlist_add,
            banlist_remove,
            banlist_update_note,
            history_list,
            history_clear,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vanity_guess_simple() {
        assert_eq!(vanity_guesses("IDPBBRISA"), vec!["IDPBBRISA".to_string()]);
    }

    #[test]
    fn vanity_guess_with_spaces() {
        assert_eq!(
            vanity_guesses("Meg Thomas BR"),
            vec!["Meg_Thomas_BR".to_string()]
        );
    }

    #[test]
    fn vanity_guess_incompatible() {
        assert!(vanity_guesses("nome com #!").is_empty());
        assert!(vanity_guesses("x").is_empty());
        assert!(vanity_guesses("").is_empty());
    }

    #[test]
    fn classify_sets_match_key() {
        let banlist = Banlist::default();
        let mk_player = |name: &str, platform: Platform| LobbyPlayer {
            steam_id: String::new(),
            name: name.to_string(),
            platform,
            avatar_url: String::new(),
            profile_url: String::new(),
            match_kind: lobby::MatchKind::None,
            note: String::new(),
            match_key: String::new(),
            stats: None,
        };
        let mut players = vec![
            mk_player("João Teste", Platform::Steam),
            mk_player("Globinho", Platform::Other),
        ];
        classify_players(&mut players, &banlist);
        assert_eq!(
            players[0].match_key,
            format!("{}|steam", matching::normalize("João Teste"))
        );
        assert_eq!(
            players[1].match_key,
            format!("{}|other", matching::normalize("Globinho"))
        );
    }
}
