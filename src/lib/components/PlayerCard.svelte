<script lang="ts">
  import { scale } from "svelte/transition";
  import type { BanPrefill, LobbyPlayer } from "../types";
  import { pushToast } from "../state.svelte";
  import { t } from "../i18n";
  import { Ban, Copy, ShieldX, ShieldQuestion, Globe } from "lucide-svelte";

  let {
    player,
    onBan,
  }: {
    player: LobbyPlayer;
    onBan: (prefill: BanPrefill) => void;
  } = $props();

  const displayName = $derived(player.name || t("common.unknownPlayer"));
  const initial = $derived([...displayName][0]?.toUpperCase() ?? "?");

  const cardStyle = $derived(
    player.match_kind === "exact"
      ? "border-accent bg-accent/10"
      : player.match_kind === "possible"
        ? "border-warn bg-warn/10"
        : "border-border bg-surface",
  );

  function copyName() {
    const text = player.steam_id || player.name;
    navigator.clipboard
      .writeText(text)
      .then(() => pushToast("info", t("toast.copied")))
      .catch(() => pushToast("error", t("toast.copyFailed")));
  }

  function formatBp(bp: number): string {
    if (bp >= 1_000_000) return `${(bp / 1_000_000).toFixed(0)}M`;
    if (bp >= 1_000) return `${(bp / 1_000).toFixed(0)}k`;
    return String(bp);
  }

  function formatHours(h: number): string {
    if (h >= 1000) return `${(h / 1000).toFixed(1)}k h`;
    return `${h.toFixed(0)} h`;
  }
</script>

<div
  in:scale={{ duration: 150, start: 0.96 }}
  class="rounded-xl border p-4 transition-colors {cardStyle}"
>
  <div class="flex items-center gap-3">
    {#if player.avatar_url}
      <img
        src={player.avatar_url}
        alt=""
        class="h-11 w-11 rounded-lg"
        loading="lazy"
      />
    {:else}
      <div
        class="flex h-11 w-11 items-center justify-center rounded-lg bg-surface-2 text-lg font-bold text-muted"
      >
        {initial}
      </div>
    {/if}

    <div class="min-w-0 flex-1">
      <p class="truncate font-semibold" title={displayName}>{displayName}</p>
      <button
        onclick={copyName}
        class="flex items-center gap-1 font-mono text-xs text-muted transition-colors hover:text-text"
        title={t("common.copy")}
      >
        {player.steam_id || t("common.noSteamId")}
        <Copy size={11} />
      </button>
    </div>

    {#if player.platform === "other"}
      <span
        class="flex items-center gap-1 rounded-full border border-border px-2 py-0.5 text-xs text-muted"
        title={t("player.otherPlatform")}
      >
        <Globe size={12} />
        {t("common.external")}
      </span>
    {:else}
      <span
        class="rounded-full border border-border px-2 py-0.5 text-xs text-muted"
        >Steam</span
      >
    {/if}
  </div>

  {#if player.stats}
    <p class="mt-2 text-xs text-muted">
      {formatBp(player.stats.bloodpoints)} BP · Surv {player.stats.survivor_rank}
      · Killer {player.stats.killer_rank} · {formatHours(player.stats.playtime_hours)}
    </p>
  {/if}

  {#if player.match_kind === "exact"}
    <div class="mt-3 flex items-start gap-2 text-sm text-accent">
      <ShieldX size={16} class="mt-0.5 shrink-0" />
      <div>
        <p class="font-semibold">{t("player.inBanlist")}</p>
        {#if player.note}
          <p class="text-xs opacity-80">{player.note}</p>
        {/if}
      </div>
    </div>
  {:else if player.match_kind === "possible"}
    <div class="mt-3 flex items-start gap-2 text-sm text-warn">
      <ShieldQuestion size={16} class="mt-0.5 shrink-0" />
      <div>
        <p class="font-semibold">{t("player.possibleBanned")}</p>
        {#if player.note}
          <p class="text-xs opacity-80">{player.note}</p>
        {/if}
      </div>
    </div>
  {:else}
    <button
      onclick={() =>
        onBan({
          steam_id: player.steam_id,
          name: player.name,
          platform: player.platform,
          avatar_url: player.avatar_url,
        })}
      class="mt-3 flex w-full items-center justify-center gap-2 rounded-lg border border-border py-1.5 text-sm text-muted transition-colors hover:border-accent hover:text-accent"
    >
      <Ban size={15} />
      {t("addBan.title")}
    </button>
  {/if}
</div>
