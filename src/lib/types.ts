export type Platform = "steam" | "other";
export type MatchKind = "none" | "exact" | "possible";

export interface TrickyStats {
  bloodpoints: number;
  survivor_rank: number;
  killer_rank: number;
  playtime_hours: number;
}

export interface LobbyPlayer {
  steam_id: string;
  name: string;
  platform: Platform;
  avatar_url: string;
  profile_url: string;
  match_kind: MatchKind;
  note: string;
  stats: TrickyStats | null;
  match_key: string;
}

export interface LobbyState {
  dbd_running: boolean;
  provider: string;
  provider_detail: string;
  players: LobbyPlayer[];
  last_update: number;
}

export interface BanEntry {
  steam_id: string;
  name: string;
  platform: Platform;
  avatar_url: string;
  note: string;
  added_at: number;
}

export interface HistoryPlayer {
  steam_id: string;
  name: string;
  platform: Platform;
  avatar_url: string;
  first_seen: number;
  last_seen: number;
  match_kind: MatchKind;
  note: string;
}

export interface HistoryMatch {
  started_at: number;
  last_seen: number;
  players: HistoryPlayer[];
}

export interface Settings {
  steam_api_key: string;
  steam_session_cookie: string;
  mock_mode: boolean;
  ocr_enabled: boolean;
  poll_interval_secs: number;
  alert_sound: boolean;
  language: string;
}

export interface SteamProfile {
  steam_id: string;
  name: string;
  avatar_url: string;
  profile_url: string;
}

export interface BanPrefill {
  steam_id: string;
  name: string;
  platform: Platform;
  avatar_url: string;
}
