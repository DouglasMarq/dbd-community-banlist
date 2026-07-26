<script lang="ts">
  import { slide } from "svelte/transition";
  import { app } from "../state.svelte";
  import type { BanPrefill } from "../types";
  import PlayerCard from "../components/PlayerCard.svelte";
  import AddBanDialog from "../components/AddBanDialog.svelte";
  import { Gamepad2, TriangleAlert, LoaderCircle } from "lucide-svelte";

  let dialogOpen = $state(false);
  let dialogPrefill = $state<BanPrefill | null>(null);

  const exactPlayers = $derived(
    app.lobby.players.filter((p) => p.match_kind === "exact"),
  );
  const possiblePlayers = $derived(
    app.lobby.players.filter((p) => p.match_kind === "possible"),
  );
  const sortedPlayers = $derived(
    [...app.lobby.players].sort((a, b) => {
      const rank = (p: typeof a) =>
        p.match_kind === "exact" ? 2 : p.match_kind === "possible" ? 1 : 0;
      return rank(b) - rank(a);
    }),
  );
  const lastUpdate = $derived(
    app.lobby.last_update
      ? new Date(app.lobby.last_update * 1000).toLocaleTimeString("pt-BR")
      : "—",
  );

  function openBanDialog(prefill: BanPrefill) {
    dialogPrefill = prefill;
    dialogOpen = true;
  }
</script>

<div class="mx-auto max-w-4xl">
  <header class="mb-5 flex items-center justify-between">
    <div>
      <h2 class="text-xl font-bold">Lobby atual</h2>
      <p class="text-sm text-muted">
        Última verificação: {lastUpdate}
      </p>
    </div>
    <div
      class="flex items-center gap-2 rounded-lg border border-border bg-surface px-3 py-2 text-sm"
    >
      <Gamepad2 size={16} class={app.lobby.dbd_running ? "text-ok" : "text-muted"} />
      {app.lobby.dbd_running ? "DBD em execução" : "DBD não detectado"}
    </div>
  </header>

  {#if exactPlayers.length > 0}
    <div
      in:slide={{ duration: 200 }}
      class="mb-4 flex items-start gap-3 rounded-xl border border-accent bg-accent/15 px-4 py-3"
    >
      <TriangleAlert size={20} class="mt-0.5 shrink-0 text-accent" />
      <div>
        <p class="font-bold text-accent">
          Atenção: {exactPlayers.length} jogador{exactPlayers.length > 1
            ? "es"
            : ""} da sua banlist {exactPlayers.length > 1
            ? "estão"
            : "está"} no lobby!
        </p>
        <p class="text-sm text-accent/80">
          {exactPlayers.map((p) => p.name).join(", ")}
        </p>
      </div>
    </div>
  {/if}

  {#if possiblePlayers.length > 0}
    <div
      in:slide={{ duration: 200 }}
      class="mb-4 flex items-start gap-3 rounded-xl border border-warn bg-warn/15 px-4 py-3"
    >
      <TriangleAlert size={20} class="mt-0.5 shrink-0 text-warn" />
      <div>
        <p class="font-bold text-warn">
          {possiblePlayers.length} possível{possiblePlayers.length > 1
            ? "is"
            : ""} banido{possiblePlayers.length > 1 ? "s" : ""} (nome parecido)
        </p>
        <p class="text-sm text-warn/80">
          {possiblePlayers.map((p) => p.name).join(", ")} — confirme antes de
          agir.
        </p>
      </div>
    </div>
  {/if}

  {#if !app.lobby.dbd_running}
    <div
      class="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border py-16 text-muted"
    >
      <Gamepad2 size={36} />
      <p>Abra o Dead by Daylight para verificar o lobby.</p>
    </div>
  {:else if app.lobby.provider === "none"}
    <div
      class="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border py-16 text-muted"
    >
      <Gamepad2 size={36} />
      <p>Nenhum provedor de lobby ativo.</p>
      <p class="max-w-md text-center text-xs">
        Ative o OCR ou o modo mock nas Configurações para verificar o lobby.
      </p>
    </div>
  {:else if app.lobby.provider_detail && sortedPlayers.length === 0}
    <div
      class="flex flex-col items-center gap-2 rounded-xl border border-dashed border-warn/50 py-16 text-warn"
    >
      <TriangleAlert size={36} />
      <p>Falha na leitura do lobby</p>
      <p class="max-w-md text-center text-xs text-muted">
        {app.lobby.provider_detail}
      </p>
    </div>
  {:else if sortedPlayers.length === 0}
    <div
      class="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border py-16 text-muted"
    >
      <LoaderCircle size={36} class="animate-spin" />
      <p>Aguardando jogadores no lobby...</p>
      <p class="text-xs">
        (o scan OCR reconhece apenas a tela de lobby — em partida/menu o
        resultado é vazio)
      </p>
    </div>
  {:else}
    <div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
      {#each sortedPlayers as player (player.steam_id || player.name + player.platform)}
        <PlayerCard {player} onBan={openBanDialog} />
      {/each}
    </div>
  {/if}
</div>

<AddBanDialog bind:open={dialogOpen} prefill={dialogPrefill} />
