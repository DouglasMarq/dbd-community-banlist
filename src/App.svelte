<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import { app, pushToast, refreshBanlist } from "./lib/state.svelte";
  import {
    getLobbyState,
    getSettings,
    onLobbyUpdate,
    requestAttention,
  } from "./lib/api";
  import { t, dateLocale } from "./lib/i18n";
  import { playAlertSound } from "./lib/sound";
  import type { LobbyPlayer } from "./lib/types";
  import Sidebar from "./lib/components/Sidebar.svelte";
  import Toasts from "./lib/components/Toasts.svelte";
  import UpdateDialog from "./lib/components/UpdateDialog.svelte";
  import { startUpdatePolling } from "./lib/updater.svelte";
  import LobbyPage from "./lib/pages/LobbyPage.svelte";
  import HistoryPage from "./lib/pages/HistoryPage.svelte";
  import BanlistPage from "./lib/pages/BanlistPage.svelte";
  import SettingsPage from "./lib/pages/SettingsPage.svelte";

  const keyOf = (p: LobbyPlayer) =>
    p.match_key || p.steam_id || `${p.name}|${p.platform}`;

  let alertedExact = new Set<string>();
  let alertedPossible = new Set<string>();
  let absentExact = new Map<string, number>();
  let absentPossible = new Map<string, number>();
  const MAX_ABSENT_TICKS = 5;

  $effect(() => {
    document.documentElement.lang = dateLocale();
  });

  function pruneAlerted(
    alerted: Set<string>,
    absent: Map<string, number>,
    present: Set<string>,
  ) {
    for (const key of [...alerted]) {
      const n = present.has(key) ? 0 : (absent.get(key) ?? 0) + 1;
      if (n >= MAX_ABSENT_TICKS) {
        alerted.delete(key);
        absent.delete(key);
      } else {
        absent.set(key, n);
      }
    }
  }

  onMount(() => {
    const stopUpdatePolling = startUpdatePolling();
    const unlistenPromise = onLobbyUpdate((lobby) => {
      if (!lobby.dbd_running) {
        alertedExact.clear();
        alertedPossible.clear();
        absentExact.clear();
        absentPossible.clear();
      } else {
        const exactNow = lobby.players.filter(
          (p) => p.match_kind === "exact",
        );
        const possibleNow = lobby.players.filter(
          (p) => p.match_kind === "possible",
        );

        const newExact = exactNow.filter((p) => !alertedExact.has(keyOf(p)));
        const newPossible = possibleNow.filter(
          (p) => !alertedPossible.has(keyOf(p)) && !alertedExact.has(keyOf(p)),
        );

        if (newExact.length > 0) {
          const names = newExact.map((p) => p.name).join(", ");
          pushToast("warn", t("toast.bannedInLobby")(names));
          if (app.settings.alert_sound) playAlertSound();
          requestAttention();
          app.page = "lobby";
        }
        if (newPossible.length > 0) {
          const names = newPossible.map((p) => p.name).join(", ");
          pushToast("info", t("toast.possibleInLobby")(names));
        }

        newExact.forEach((p) => alertedExact.add(keyOf(p)));
        newPossible.forEach((p) => alertedPossible.add(keyOf(p)));

        const exactIds = new Set(exactNow.map(keyOf));
        const possibleIds = new Set(possibleNow.map(keyOf));
        pruneAlerted(alertedExact, absentExact, exactIds);
        pruneAlerted(alertedPossible, absentPossible, possibleIds);
      }

      app.lobby = lobby;
    });

    void (async () => {
      try {
        app.settings = await getSettings();
        const fetched = await getLobbyState();
        if (fetched.last_update >= app.lobby.last_update) app.lobby = fetched;
        await refreshBanlist();
      } catch (e) {
        pushToast("error", t("toast.loadFailed")(e));
      }
    })();

    return () => {
      stopUpdatePolling();
      unlistenPromise.then((unlisten) => unlisten()).catch(() => {});
    };
  });
</script>

<div class="flex h-screen overflow-hidden bg-bg text-text">
  <Sidebar />

  <main class="flex-1 overflow-y-auto p-6">
    {#if app.page === "lobby"}
      <div in:fade={{ duration: 150 }}>
        <LobbyPage />
      </div>
    {:else if app.page === "history"}
      <div in:fade={{ duration: 150 }}>
        <HistoryPage />
      </div>
    {:else if app.page === "banlist"}
      <div in:fade={{ duration: 150 }}>
        <BanlistPage />
      </div>
    {:else}
      <div in:fade={{ duration: 150 }}>
        <SettingsPage />
      </div>
    {/if}
  </main>
</div>

<Toasts />
<UpdateDialog />
