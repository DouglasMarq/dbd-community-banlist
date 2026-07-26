<script lang="ts">
  import { onMount } from "svelte";
  import { Switch } from "bits-ui";
  import { getVersion } from "@tauri-apps/api/app";
  import { app, pushToast } from "../state.svelte";
  import { getSettings, saveSettings } from "../api";
  import { updater, checkForUpdates } from "../updater.svelte";
  import type { Settings } from "../types";
  import { Save, LoaderCircle, Info, RefreshCw } from "lucide-svelte";

  let form = $state<Settings>({ ...app.settings });
  let saving = $state(false);
  let currentVersion = $state("");

  onMount(async () => {
    const untouched = JSON.stringify(form);
    try {
      const s = await getSettings();
      if (JSON.stringify(form) === untouched) form = s;
    } catch (e) {
      pushToast("error", `Falha ao carregar configurações: ${e}`);
    }
    currentVersion = await getVersion().catch(() => "");
  });

  async function salvar() {
    saving = true;
    try {
      form.poll_interval_secs = Math.min(
        300,
        Math.max(2, Number(form.poll_interval_secs) || 2),
      );
      await saveSettings({ ...form });
      app.settings = { ...form };
      pushToast("success", "Configurações salvas");
    } catch (e) {
      pushToast("error", String(e));
    } finally {
      saving = false;
    }
  }
</script>

<div class="mx-auto max-w-2xl">
  <header class="mb-5">
    <h2 class="text-xl font-bold">Configurações</h2>
    <p class="text-sm text-muted">Steam API, provedor de lobby e alertas</p>
  </header>

  <div class="space-y-6">
    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-1 font-semibold">Steam Web API</h3>
      <p class="mb-3 text-xs text-muted">
        Usada para buscar nick/avatar atualizados das entradas Steam da
        banlist e para adicionar manualmente por SteamID/URL. Gere sua chave
        em
        <span class="font-mono text-text">steamcommunity.com/dev/apikey</span>
      </p>
      <label class="mb-1 block text-xs text-muted" for="api-key">
        API key
      </label>
      <input
        id="api-key"
        type="password"
        bind:value={form.steam_api_key}
        placeholder="XXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX"
        class="w-full rounded-lg border border-border bg-surface-2 px-3 py-2 font-mono text-sm outline-none focus:border-accent"
      />

      <div class="mt-4">
        <label class="mb-1 block text-xs text-muted" for="session-cookie">
          Cookie steamLoginSecure (opcional — fallback da resolução de SteamID)
        </label>
        <input
          id="session-cookie"
          type="password"
          bind:value={form.steam_session_cookie}
          placeholder="76561198...%7C%7C..."
          class="w-full rounded-lg border border-border bg-surface-2 px-3 py-2 font-mono text-sm outline-none focus:border-accent"
        />
        <p class="mt-1 text-xs text-muted">
          O app primeiro tenta resolver o SteamID pelo palpite de vanity
          (anônimo, sem cookie). Se falhar, usa este cookie na busca de
          usuários do steamcommunity. Como obter: steamcommunity.com logado →
          F12 → Application → Cookies → copie o valor de
          <span class="font-mono text-text">steamLoginSecure</span>. Fica
          salvo só localmente e é enviado apenas ao steamcommunity.com.
        </p>
      </div>
    </section>

    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-3 font-semibold">Provedor de lobby</h3>

      <div class="mb-4 flex items-center justify-between gap-4">
        <div>
          <p class="text-sm">OCR (leitura de tela)</p>
          <p class="text-xs text-muted">
            Lê os nomes do lobby com o OCR nativo do Windows
          </p>
        </div>
        <Switch.Root
          bind:checked={form.ocr_enabled}
          class="relative h-6 w-11 shrink-0 rounded-full bg-border transition-colors data-[state=checked]:bg-ok"
        >
          <Switch.Thumb
            class="absolute left-0.5 top-0.5 h-5 w-5 rounded-full bg-white transition-transform data-[state=checked]:translate-x-5"
          />
        </Switch.Root>
      </div>

      <div class="flex items-center justify-between gap-4">
        <div>
          <p class="text-sm">Modo mock (simulado)</p>
          <p class="text-xs text-muted">
            Simula um lobby rotativo (usado quando o OCR está desligado)
          </p>
        </div>
        <Switch.Root
          bind:checked={form.mock_mode}
          class="relative h-6 w-11 shrink-0 rounded-full bg-border transition-colors data-[state=checked]:bg-ok"
        >
          <Switch.Thumb
            class="absolute left-0.5 top-0.5 h-5 w-5 rounded-full bg-white transition-transform data-[state=checked]:translate-x-5"
          />
        </Switch.Root>
      </div>

      {#if form.ocr_enabled}
        <div
          class="mt-3 flex items-start gap-2 rounded-lg bg-surface-2 px-3 py-2 text-xs text-muted"
        >
          <Info size={14} class="mt-0.5 shrink-0" />
          <p>
            O scan roda só com o DBD aberto e visível (não minimizado).
            Jogadores em modo anônimo (nome igual ao do personagem) são
            ignorados. A correspondência é por nome — SteamID só existe para
            entradas adicionadas manualmente.
          </p>
        </div>
      {/if}
    </section>

    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-3 font-semibold">Monitoramento</h3>

      <div class="mb-4">
        <label class="mb-1 block text-xs text-muted" for="poll-interval">
          Intervalo de verificação do lobby/OCR (segundos, mín. 2)
        </label>
        <input
          id="poll-interval"
          type="number"
          min="2"
          max="300"
          bind:value={form.poll_interval_secs}
          class="w-32 rounded-lg border border-border bg-surface-2 px-3 py-2 text-sm outline-none focus:border-accent"
        />
      </div>

      <div class="flex items-center justify-between gap-4">
        <div>
          <p class="text-sm">Som de alerta</p>
          <p class="text-xs text-muted">
            Toca quando um banido é detectado no lobby
          </p>
        </div>
        <Switch.Root
          bind:checked={form.alert_sound}
          class="relative h-6 w-11 shrink-0 rounded-full bg-border transition-colors data-[state=checked]:bg-ok"
        >
          <Switch.Thumb
            class="absolute left-0.5 top-0.5 h-5 w-5 rounded-full bg-white transition-transform data-[state=checked]:translate-x-5"
          />
        </Switch.Root>
      </div>
    </section>

    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-1 font-semibold">Atualizações</h3>
      <p class="mb-3 text-xs text-muted">
        O app verifica automaticamente a cada 1 hora
        {#if currentVersion}
          · versão atual: <span class="font-mono text-text">{currentVersion}</span>
        {/if}
      </p>
      <button
        onclick={() => checkForUpdates(true)}
        disabled={updater.checking}
        class="flex items-center gap-2 rounded-lg bg-surface-2 px-4 py-2 text-sm transition-colors hover:bg-border disabled:opacity-40"
      >
        {#if updater.checking}
          <LoaderCircle size={15} class="animate-spin" />
          Verificando...
        {:else}
          <RefreshCw size={15} />
          Verificar agora
        {/if}
      </button>
    </section>

    <button
      onclick={salvar}
      disabled={saving}
      class="flex items-center gap-2 rounded-lg bg-accent px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-accent-hover disabled:opacity-40"
    >
      {#if saving}
        <LoaderCircle size={16} class="animate-spin" />
      {:else}
        <Save size={16} />
      {/if}
      Salvar
    </button>
  </div>
</div>
