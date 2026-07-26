import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow, UserAttentionType } from "@tauri-apps/api/window";
import type {
  BanEntry,
  HistoryMatch,
  LobbyState,
  Platform,
  Settings,
  SteamProfile,
} from "./types";

export const getLobbyState = () => invoke<LobbyState>("get_lobby_state");

export const getSettings = () => invoke<Settings>("get_settings");

export const saveSettings = (settings: Settings) =>
  invoke<void>("save_settings", { settings });

export const banlistList = () => invoke<BanEntry[]>("banlist_list");

export const banlistAdd = (
  steamId: string,
  name: string,
  platform: Platform,
  avatarUrl: string,
  note: string,
) => invoke<void>("banlist_add", { steamId, name, platform, avatarUrl, note });

export const banlistRemove = (key: string, platform: Platform) =>
  invoke<void>("banlist_remove", { key, platform });

export const banlistUpdateNote = (
  key: string,
  platform: Platform,
  note: string,
) => invoke<void>("banlist_update_note", { key, platform, note });

export const resolveSteamProfile = (input: string) =>
  invoke<SteamProfile>("resolve_steam_profile", { input });

export const historyList = () => invoke<HistoryMatch[]>("history_list");

export const historyClear = () => invoke<void>("history_clear");

export const onLobbyUpdate = (
  handler: (lobby: LobbyState) => void,
) => listen<LobbyState>("lobby-update", (event) => handler(event.payload));

export function requestAttention() {
  void getCurrentWindow()
    .requestUserAttention(UserAttentionType.Critical)
    .catch(() => {});
}
