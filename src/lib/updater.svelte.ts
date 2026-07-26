import { check, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { pushToast } from "./state.svelte";
import { t } from "./i18n";

export const UPDATE_CHECK_INTERVAL_MS = 60 * 60 * 1000;

export const updater = $state({
  dialogOpen: false,
  version: "",
  notes: "",
  checking: false,
  installing: false,
  progress: 0,
});

let pending: Update | null = null;
let declined = false;

export async function checkForUpdates(manual = false) {
  if (updater.checking || updater.installing) return;
  if (!manual && declined) return;
  updater.checking = true;
  try {
    const update = await check();
    if (!update) {
      if (manual) pushToast("success", t("toast.latestVersion"));
      return;
    }
    pending = update;
    updater.version = update.version;
    updater.notes = update.body ?? "";
    updater.progress = 0;
    updater.dialogOpen = true;
  } catch (e) {
    if (manual) pushToast("error", t("toast.updateCheckFailed")(e));
  } finally {
    updater.checking = false;
  }
}

export function declineUpdate() {
  declined = true;
  pending = null;
  updater.dialogOpen = false;
}

export async function installUpdate() {
  if (!pending || updater.installing) return;
  updater.installing = true;
  try {
    let total = 0;
    let downloaded = 0;
    await pending.downloadAndInstall((event) => {
      switch (event.event) {
        case "Started":
          total = event.data.contentLength ?? 0;
          break;
        case "Progress":
          downloaded += event.data.chunkLength;
          if (total > 0) {
            updater.progress = Math.min(
              100,
              Math.round((downloaded / total) * 100),
            );
          }
          break;
        case "Finished":
          updater.progress = 100;
          break;
      }
    });
    await relaunch();
  } catch (e) {
    pushToast("error", t("toast.updateInstallFailed")(e));
    updater.installing = false;
  }
}

export function startUpdatePolling() {
  const first = setTimeout(() => void checkForUpdates(), 15_000);
  const timer = setInterval(
    () => void checkForUpdates(),
    UPDATE_CHECK_INTERVAL_MS,
  );
  return () => {
    clearTimeout(first);
    clearInterval(timer);
  };
}
