<script lang="ts">
  import { Dialog } from "bits-ui";
  import type { BanPrefill } from "../types";
  import { resolveSteamProfile, banlistAdd } from "../api";
  import { refreshBanlist, pushToast } from "../state.svelte";
  import { Search, LoaderCircle } from "lucide-svelte";

  let {
    open = $bindable(false),
    prefill = null,
  }: {
    open: boolean;
    prefill?: BanPrefill | null;
  } = $props();

  let input = $state("");
  let note = $state("");
  let profile = $state<BanPrefill | null>(null);
  let loading = $state(false);
  let error = $state("");
  let requestSeq = 0;

  $effect(() => {
    if (open) {
      requestSeq++;
      profile = prefill ?? null;
      input = "";
      note = "";
      error = "";
      loading = false;
    }
  });

  const isCurrent = (seq: number) => seq === requestSeq && open;

  async function buscar() {
    if (loading || !input.trim()) return;
    const seq = ++requestSeq;
    loading = true;
    error = "";
    try {
      const p = await resolveSteamProfile(input);
      if (!isCurrent(seq)) return;
      profile = {
        steam_id: p.steam_id,
        name: p.name,
        platform: "steam",
        avatar_url: p.avatar_url,
      };
    } catch (e) {
      if (!isCurrent(seq)) return;
      error = String(e);
      profile = null;
    } finally {
      if (seq === requestSeq) loading = false;
    }
  }

  async function confirmar() {
    if (!profile || loading) return;
    const seq = ++requestSeq;
    loading = true;
    error = "";
    try {
      await banlistAdd(
        profile.steam_id,
        profile.name,
        profile.platform,
        profile.avatar_url,
        note.trim(),
      );
      void refreshBanlist().catch(() => {});
      if (!isCurrent(seq)) return;
      pushToast("success", `${profile.name || profile.steam_id} banido`);
      open = false;
    } catch (e) {
      if (isCurrent(seq)) error = String(e);
    } finally {
      if (seq === requestSeq) loading = false;
    }
  }
</script>

<Dialog.Root bind:open>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-40 bg-black/60" />
    <Dialog.Content
      class="fixed left-1/2 top-1/2 z-50 w-[440px] -translate-x-1/2 -translate-y-1/2 rounded-xl border border-border bg-surface p-6 shadow-2xl"
    >
      <Dialog.Title class="mb-4 text-lg font-bold">
        Adicionar à banlist
      </Dialog.Title>

      {#if !prefill}
        <div class="mb-4">
          <label class="mb-1 block text-xs text-muted" for="steam-input">
            SteamID64, URL do perfil ou vanity (requer API key)
          </label>
          <div class="flex gap-2">
            <input
              id="steam-input"
              bind:value={input}
              onkeydown={(e) => e.key === "Enter" && buscar()}
              placeholder="76561198... ou steamcommunity.com/id/..."
              class="flex-1 rounded-lg border border-border bg-surface-2 px-3 py-2 text-sm outline-none focus:border-accent"
            />
            <button
              onclick={buscar}
              disabled={loading || !input.trim()}
              class="flex items-center gap-1 rounded-lg bg-surface-2 px-3 py-2 text-sm transition-colors hover:bg-border disabled:opacity-40"
            >
              {#if loading}
                <LoaderCircle size={15} class="animate-spin" />
              {:else}
                <Search size={15} />
              {/if}
              Buscar
            </button>
          </div>
          <p class="mt-1 text-xs text-muted">
            Jogadores de outras plataformas (globinho) só podem ser banidos a
            partir do lobby, pelo nome.
          </p>
        </div>
      {/if}

      {#if profile}
        <div
          class="mb-4 flex items-center gap-3 rounded-lg border border-border bg-surface-2 p-3"
        >
          {#if profile.avatar_url}
            <img src={profile.avatar_url} alt="" class="h-11 w-11 rounded-lg" />
          {:else}
            <div
              class="flex h-11 w-11 items-center justify-center rounded-lg bg-surface text-lg font-bold text-muted"
            >
              {(profile.name || "?").charAt(0).toUpperCase()}
            </div>
          {/if}
          <div class="min-w-0">
            <p class="truncate font-semibold">
              {profile.name || "Jogador desconhecido"}
            </p>
            <p class="font-mono text-xs text-muted">
              {profile.steam_id || "sem SteamID"} · {profile.platform ===
              "other"
                ? "externo"
                : "Steam"}
            </p>
          </div>
        </div>

        <div class="mb-4">
          <label class="mb-1 block text-xs text-muted" for="note-input">
            Nota (opcional)
          </label>
          <textarea
            id="note-input"
            bind:value={note}
            rows="2"
            placeholder="Ex.: facecamper, tóxico no chat..."
            class="w-full resize-none rounded-lg border border-border bg-surface-2 px-3 py-2 text-sm outline-none focus:border-accent"
          ></textarea>
        </div>
      {/if}

      {#if error}
        <p class="mb-4 rounded-lg bg-accent/10 px-3 py-2 text-sm text-accent">
          {error}
        </p>
      {/if}

      <div class="flex justify-end gap-2">
        <Dialog.Close
          class="rounded-lg px-4 py-2 text-sm text-muted transition-colors hover:bg-surface-2 hover:text-text"
        >
          Cancelar
        </Dialog.Close>
        <button
          onclick={confirmar}
          disabled={!profile || loading}
          class="rounded-lg bg-accent px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-accent-hover disabled:opacity-40"
        >
          Banir
        </button>
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
