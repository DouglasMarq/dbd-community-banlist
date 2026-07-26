<script lang="ts">
  import { onMount } from "svelte";
  import { Switch } from "bits-ui";
  import { getVersion } from "@tauri-apps/api/app";
  import { app, pushToast } from "../state.svelte";
  import { getSettings, saveSettings } from "../api";
  import { updater, checkForUpdates } from "../updater.svelte";
  import { t, fmtError } from "../i18n";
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
      pushToast("error", t("toast.settingsLoadFailed")(e));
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
      pushToast("success", t("toast.settingsSaved"));
    } catch (e) {
      pushToast("error", fmtError(e));
    } finally {
      saving = false;
    }
  }
</script>

<div class="mx-auto max-w-2xl">
  <header class="mb-5">
    <h2 class="text-xl font-bold">{t("settings.title")}</h2>
    <p class="text-sm text-muted">{t("settings.subtitle")}</p>
  </header>

  <div class="space-y-6">
    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-1 font-semibold">{t("settings.language")}</h3>
      <p class="mb-3 text-xs text-muted">
        {t("settings.languageHelp")}
      </p>
      <label class="sr-only" for="language">{t("settings.language")}</label>
      <select
        id="language"
        bind:value={form.language}
        class="w-48 rounded-lg border border-border bg-surface-2 px-3 py-2 text-sm outline-none focus:border-accent"
      >
        <option value="auto">{t("settings.languageAuto")}</option>
        <option value="pt">Português</option>
        <option value="en">English</option>
      </select>
    </section>

    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-1 font-semibold">{t("settings.steamApi")}</h3>
      <p class="mb-3 text-xs text-muted">
        {t("settings.steamApiHelp")}
        {t("settings.steamApiKeyGen")}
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
          {t("settings.cookieLabel")}
        </label>
        <input
          id="session-cookie"
          type="password"
          bind:value={form.steam_session_cookie}
          placeholder="76561198...%7C%7C..."
          class="w-full rounded-lg border border-border bg-surface-2 px-3 py-2 font-mono text-sm outline-none focus:border-accent"
        />
        <p class="mt-1 text-xs text-muted">
          {t("settings.cookieHelp1")}
          <span class="font-mono text-text">steamLoginSecure</span>{t(
            "settings.cookieHelp2",
          )}
        </p>
      </div>
    </section>

    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-3 font-semibold">{t("settings.lobbyProvider")}</h3>

      <div class="mb-4 flex items-center justify-between gap-4">
        <div>
          <p class="text-sm">{t("settings.ocr")}</p>
          <p class="text-xs text-muted">
            {t("settings.ocrHelp")}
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
          <p class="text-sm">{t("settings.mock")}</p>
          <p class="text-xs text-muted">
            {t("settings.mockHelp")}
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
            {t("settings.ocrInfo")}
          </p>
        </div>
      {/if}
    </section>

    <section class="rounded-xl border border-border bg-surface p-5">
      <h3 class="mb-3 font-semibold">{t("settings.monitoring")}</h3>

      <div class="mb-4">
        <label class="mb-1 block text-xs text-muted" for="poll-interval">
          {t("settings.pollInterval")}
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
          <p class="text-sm">{t("settings.alertSound")}</p>
          <p class="text-xs text-muted">
            {t("settings.alertSoundHelp")}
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
      <h3 class="mb-1 font-semibold">{t("settings.updates")}</h3>
      <p class="mb-3 text-xs text-muted">
        {t("settings.updatesHelp")}
        {#if currentVersion}
          · {t("settings.currentVersion")}
          <span class="font-mono text-text">{currentVersion}</span>
        {/if}
      </p>
      <button
        onclick={() => checkForUpdates(true)}
        disabled={updater.checking}
        class="flex items-center gap-2 rounded-lg bg-surface-2 px-4 py-2 text-sm transition-colors hover:bg-border disabled:opacity-40"
      >
        {#if updater.checking}
          <LoaderCircle size={15} class="animate-spin" />
          {t("settings.checking")}
        {:else}
          <RefreshCw size={15} />
          {t("settings.checkNow")}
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
      {t("settings.save")}
    </button>
  </div>
</div>
