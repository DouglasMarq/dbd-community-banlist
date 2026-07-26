<script lang="ts">
  import { onMount } from "svelte";
  import { slide } from "svelte/transition";
  import { pushToast } from "../state.svelte";
  import { historyList, historyClear } from "../api";
  import type {
    BanPrefill,
    HistoryMatch,
    HistoryPlayer,
    LobbyPlayer,
  } from "../types";
  import PlayerCard from "../components/PlayerCard.svelte";
  import AddBanDialog from "../components/AddBanDialog.svelte";
  import { History, Trash2, LoaderCircle, ShieldX } from "lucide-svelte";

  let matches = $state<HistoryMatch[]>([]);
  let loading = $state(true);
  let dialogOpen = $state(false);
  let dialogPrefill = $state<BanPrefill | null>(null);
  let confirmClear = $state(false);

  async function refresh() {
    try {
      matches = await historyList();
    } catch (e) {
      pushToast("error", `Falha ao carregar histórico: ${e}`);
    } finally {
      loading = false;
    }
  }

  onMount(refresh);

  let wasDialogOpen = false;
  $effect(() => {
    if (wasDialogOpen && !dialogOpen) void refresh();
    wasDialogOpen = dialogOpen;
  });

  function openBanDialog(prefill: BanPrefill) {
    dialogPrefill = prefill;
    dialogOpen = true;
  }

  const asLobbyPlayer = (p: HistoryPlayer): LobbyPlayer => ({
    ...p,
    profile_url: "",
    match_key: "",
    stats: null,
  });

  const bannedIn = (m: HistoryMatch) =>
    m.players.filter((p) => p.match_kind === "exact").length;

  function formatMatchDate(ts: number): string {
    return new Date(ts * 1000).toLocaleString("pt-BR", {
      day: "2-digit",
      month: "2-digit",
      hour: "2-digit",
      minute: "2-digit",
    });
  }

  async function clearHistory() {
    if (!confirmClear) {
      confirmClear = true;
      setTimeout(() => (confirmClear = false), 3000);
      return;
    }
    confirmClear = false;
    try {
      await historyClear();
      matches = [];
      pushToast("success", "Histórico limpo");
    } catch (e) {
      pushToast("error", `Falha ao limpar histórico: ${e}`);
    }
  }
</script>

<div class="mx-auto max-w-4xl">
  <header class="mb-5 flex items-center justify-between">
    <div>
      <h2 class="text-xl font-bold">Histórico</h2>
      <p class="text-sm text-muted">
        Jogadores vistos nos últimos lobbies — banimentos podem ser feitos aqui,
        no pós-jogo.
      </p>
    </div>
    {#if matches.length > 0}
      <button
        onclick={clearHistory}
        class="flex items-center gap-2 rounded-lg border border-border px-3 py-2 text-sm text-muted transition-colors hover:border-accent hover:text-accent"
      >
        <Trash2 size={15} />
        {confirmClear ? "Confirmar limpeza?" : "Limpar histórico"}
      </button>
    {/if}
  </header>

  {#if loading}
    <div
      class="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border py-16 text-muted"
    >
      <LoaderCircle size={36} class="animate-spin" />
      <p>Carregando histórico...</p>
    </div>
  {:else if matches.length === 0}
    <div
      class="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border py-16 text-muted"
    >
      <History size={36} />
      <p>Nenhum lobby registrado ainda.</p>
      <p class="max-w-md text-center text-xs">
        Com o OCR ligado, os jogadores de cada lobby ficam guardados aqui por
        30 dias — mesmo quem saiu antes da partida começar.
      </p>
    </div>
  {:else}
    <div class="flex flex-col gap-6">
      {#each matches as m (m.started_at)}
        <section in:slide={{ duration: 150 }}>
          <div class="mb-2 flex items-center gap-3">
            <h3 class="text-sm font-semibold">
              {formatMatchDate(m.started_at)}
            </h3>
            <span class="text-xs text-muted">
              {m.players.length} jogador{m.players.length > 1 ? "es" : ""}
            </span>
            {#if bannedIn(m) > 0}
              <span
                class="flex items-center gap-1 rounded-full bg-accent/15 px-2 py-0.5 text-xs font-semibold text-accent"
              >
                <ShieldX size={12} />
                {bannedIn(m)} banido{bannedIn(m) > 1 ? "s" : ""}
              </span>
            {/if}
          </div>
          <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
            {#each m.players as player (player.steam_id || player.name + player.platform)}
              <PlayerCard player={asLobbyPlayer(player)} onBan={openBanDialog} />
            {/each}
          </div>
        </section>
      {/each}
    </div>
  {/if}
</div>

<AddBanDialog bind:open={dialogOpen} prefill={dialogPrefill} />
