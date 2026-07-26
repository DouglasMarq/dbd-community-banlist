<script lang="ts">
  import { app } from "../state.svelte";
  import type { Page } from "../state.svelte";
  import { t } from "../i18n";
  import { ShieldAlert, Users, History, ListX, Settings } from "lucide-svelte";

  const items = $derived([
    { id: "lobby" as Page, label: t("nav.lobby"), icon: Users },
    { id: "history" as Page, label: t("nav.history"), icon: History },
    { id: "banlist" as Page, label: t("nav.banlist"), icon: ListX },
    { id: "settings" as Page, label: t("nav.settings"), icon: Settings },
  ]);

  const exactCount = $derived(
    app.lobby.players.filter((p) => p.match_kind === "exact").length,
  );
  const possibleCount = $derived(
    app.lobby.players.filter((p) => p.match_kind === "possible").length,
  );

  const providerLabel: Record<string, string> = {
    ocr: "OCR",
    mock: "Mock",
    none: "—",
  };
</script>

<aside
  class="flex w-56 flex-col border-r border-border bg-surface px-4 py-5"
>
  <div class="mb-6 flex items-center gap-2 px-1">
    <ShieldAlert size={22} class="text-accent" />
    <div>
      <h1 class="text-sm font-bold leading-tight">DBD Community</h1>
      <p class="text-xs text-muted">Banlist</p>
    </div>
  </div>

  <nav class="flex flex-col gap-1">
    {#each items as item (item.id)}
      <button
        onclick={() => (app.page = item.id)}
        class="flex items-center gap-3 rounded-lg px-3 py-2 text-sm transition-colors
          {app.page === item.id
          ? 'bg-surface-2 text-text'
          : 'text-muted hover:bg-surface-2 hover:text-text'}"
      >
        <item.icon size={18} />
        {item.label}
        {#if item.id === "banlist" && app.banlist.length > 0}
          <span
            class="ml-auto rounded-full bg-surface px-2 py-0.5 text-xs text-muted"
          >
            {app.banlist.length}
          </span>
        {/if}
      </button>
    {/each}
  </nav>

  <div class="mt-auto space-y-2 border-t border-border pt-4 text-xs">
    <div class="flex items-center gap-2 px-1">
      <span
        class="h-2.5 w-2.5 rounded-full {app.lobby.dbd_running
          ? 'bg-ok'
          : 'bg-muted'}"
      ></span>
      <span class="text-muted">
        {app.lobby.dbd_running ? t("sidebar.dbdOpen") : t("sidebar.dbdClosed")}
      </span>
    </div>
    <div class="flex items-center justify-between px-1 text-muted">
      <span>{t("sidebar.provider")}</span>
      <span>{providerLabel[app.lobby.provider] ?? app.lobby.provider}</span>
    </div>
    {#if exactCount > 0}
      <div
        class="rounded-lg bg-accent/15 px-3 py-2 font-semibold text-accent"
      >
        {t("sidebar.bannedInLobby")(exactCount)}
      </div>
    {/if}
    {#if possibleCount > 0}
      <div
        class="rounded-lg bg-warn/15 px-3 py-2 font-semibold text-warn"
      >
        {t("sidebar.possibleBanned")(possibleCount)}
      </div>
    {/if}
  </div>
</aside>
