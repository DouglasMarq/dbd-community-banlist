<script lang="ts">
  import { onDestroy } from "svelte";
  import { fade } from "svelte/transition";
  import { app, refreshBanlist, pushToast } from "../state.svelte";
  import { banlistRemove, banlistUpdateNote } from "../api";
  import { t, dateLocale, fmtError } from "../i18n";
  import type { BanEntry } from "../types";
  import AddBanDialog from "../components/AddBanDialog.svelte";
  import {
    Plus,
    Trash2,
    Search,
    Check,
    Pencil,
    ListX,
    Globe,
  } from "lucide-svelte";

  let dialogOpen = $state(false);
  let search = $state("");
  let editingKey = $state<string | null>(null);
  let editNote = $state("");
  let confirmRemoveKey = $state<string | null>(null);
  let confirmTimer: ReturnType<typeof setTimeout> | null = null;

  const keyOf = (e: BanEntry) => e.steam_id || `${e.platform}:${e.name}`;
  const cmdKey = (e: BanEntry) => e.steam_id || e.name;

  const filtered = $derived.by(() => {
    const q = search.trim().toLowerCase();
    if (!q) return app.banlist;
    return app.banlist.filter(
      (e) =>
        e.name.toLowerCase().includes(q) ||
        e.steam_id.includes(q) ||
        e.note.toLowerCase().includes(q),
    );
  });

  function startEdit(key: string, note: string) {
    editingKey = key;
    editNote = note;
  }

  async function saveNote(entry: BanEntry) {
    try {
      await banlistUpdateNote(cmdKey(entry), entry.platform, editNote.trim());
      await refreshBanlist();
      editingKey = null;
    } catch (e) {
      pushToast("error", fmtError(e));
    }
  }

  async function remove(entry: BanEntry) {
    const key = keyOf(entry);
    if (confirmRemoveKey !== key) {
      confirmRemoveKey = key;
      confirmTimer = setTimeout(() => {
        if (confirmRemoveKey === key) confirmRemoveKey = null;
      }, 3000);
      return;
    }
    try {
      await banlistRemove(cmdKey(entry), entry.platform);
      await refreshBanlist();
      confirmRemoveKey = null;
      pushToast("info", t("toast.removed"));
    } catch (e) {
      pushToast("error", fmtError(e));
    }
  }

  onDestroy(() => {
    if (confirmTimer !== null) clearTimeout(confirmTimer);
  });
</script>

<div class="mx-auto max-w-4xl">
  <header class="mb-5 flex items-center justify-between gap-4">
    <div>
      <h2 class="text-xl font-bold">Banlist</h2>
      <p class="text-sm text-muted">
        {t("banlist.count")(app.banlist.length)}
      </p>
    </div>
    <button
      onclick={() => (dialogOpen = true)}
      class="flex items-center gap-2 rounded-lg bg-accent px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-accent-hover"
    >
      <Plus size={16} />
      {t("banlist.add")}
    </button>
  </header>

  <div class="mb-4 flex items-center gap-2 rounded-lg border border-border bg-surface px-3 py-2">
    <Search size={16} class="text-muted" />
    <input
      bind:value={search}
      placeholder={t("banlist.searchPlaceholder")}
      class="flex-1 bg-transparent text-sm outline-none"
    />
  </div>

  {#if filtered.length === 0}
    <div
      class="flex flex-col items-center gap-2 rounded-xl border border-dashed border-border py-16 text-muted"
    >
      <ListX size={36} />
      <p>
        {app.banlist.length === 0
          ? t("banlist.empty")
          : t("banlist.noResults")}
      </p>
    </div>
  {:else}
    <div class="space-y-2">
      {#each filtered as entry (keyOf(entry))}
        <div
          in:fade={{ duration: 120 }}
          class="flex items-center gap-3 rounded-xl border border-border bg-surface px-4 py-3"
        >
          {#if entry.avatar_url}
            <img src={entry.avatar_url} alt="" class="h-10 w-10 rounded-lg" loading="lazy" />
          {:else}
            <div
              class="flex h-10 w-10 items-center justify-center rounded-lg bg-surface-2 font-bold text-muted"
            >
              {(entry.name || "?").charAt(0).toUpperCase()}
            </div>
          {/if}

          <div class="min-w-0 flex-1">
            <div class="flex items-center gap-2">
              <p class="truncate font-semibold">
                {entry.name || t("common.unknownPlayer")}
              </p>
              {#if entry.platform === "other"}
                <Globe size={13} class="shrink-0 text-muted" />
              {/if}
            </div>
            <p class="font-mono text-xs text-muted">
              {entry.steam_id || t("common.noSteamId")}
            </p>
          </div>

          <div class="w-64">
            {#if editingKey === keyOf(entry)}
              <div class="flex gap-1">
                <input
                  bind:value={editNote}
                  onkeydown={(e) => e.key === "Enter" && saveNote(entry)}
                  class="flex-1 rounded border border-border bg-surface-2 px-2 py-1 text-xs outline-none focus:border-accent"
                  placeholder={t("banlist.notePlaceholder")}
                />
                <button
                  onclick={() => saveNote(entry)}
                  class="rounded p-1 text-ok hover:bg-surface-2"
                  aria-label={t("banlist.saveNote")}
                >
                  <Check size={15} />
                </button>
              </div>
            {:else}
              <button
                onclick={() => startEdit(keyOf(entry), entry.note)}
                class="flex w-full items-center gap-1 truncate text-left text-xs text-muted hover:text-text"
                title={t("banlist.editNote")}
              >
                <Pencil size={11} class="shrink-0" />
                {entry.note || t("banlist.addNote")}
              </button>
            {/if}
          </div>

          <span class="w-20 text-right text-xs text-muted">
            {new Date(entry.added_at * 1000).toLocaleDateString(dateLocale())}
          </span>

          <button
            onclick={() => remove(entry)}
            class="rounded-lg p-2 transition-colors
              {confirmRemoveKey === keyOf(entry)
              ? 'bg-accent text-white'
              : 'text-muted hover:bg-accent/10 hover:text-accent'}"
            title={confirmRemoveKey === keyOf(entry)
              ? t("banlist.confirmRemove")
              : t("banlist.remove")}
          >
            <Trash2 size={16} />
          </button>
        </div>
      {/each}
    </div>
  {/if}
</div>

<AddBanDialog bind:open={dialogOpen} />
