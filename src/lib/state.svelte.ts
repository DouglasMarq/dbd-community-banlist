import type { BanEntry, LobbyState, Settings } from "./types";
import { banlistList } from "./api";

export type Page = "lobby" | "history" | "banlist" | "settings";

export const app = $state({
  page: "lobby" as Page,
  lobby: {
    dbd_running: false,
    provider: "none",
    provider_detail: "",
    players: [],
    last_update: 0,
  } as LobbyState,
  banlist: [] as BanEntry[],
  settings: {
    steam_api_key: "",
    steam_session_cookie: "",
    mock_mode: false,
    ocr_enabled: true,
    poll_interval_secs: 5,
    alert_sound: true,
    language: "auto",
  } as Settings,
});

export async function refreshBanlist() {
  app.banlist = await banlistList();
}

export interface Toast {
  id: number;
  kind: "info" | "success" | "warn" | "error";
  message: string;
}

export const toasts = $state<Toast[]>([]);

let nextToastId = 1;

export function pushToast(kind: Toast["kind"], message: string) {
  const id = nextToastId++;
  toasts.push({ id, kind, message });
  setTimeout(() => {
    const i = toasts.findIndex((t) => t.id === id);
    if (i >= 0) toasts.splice(i, 1);
  }, 4500);
}

export function removeToast(id: number) {
  const i = toasts.findIndex((t) => t.id === id);
  if (i >= 0) toasts.splice(i, 1);
}
