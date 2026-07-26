<script lang="ts">
  import { Dialog } from "bits-ui";
  import { updater, installUpdate, declineUpdate } from "../updater.svelte";
  import { t } from "../i18n";
  import { Download, LoaderCircle } from "lucide-svelte";

  function onOpenChange(open: boolean) {
    if (!open && !updater.installing) declineUpdate();
  }
</script>

<Dialog.Root open={updater.dialogOpen} {onOpenChange}>
  <Dialog.Portal>
    <Dialog.Overlay class="fixed inset-0 z-40 bg-black/60" />
    <Dialog.Content
      class="fixed left-1/2 top-1/2 z-50 w-[440px] -translate-x-1/2 -translate-y-1/2 rounded-xl border border-border bg-surface p-6 shadow-2xl"
    >
      <Dialog.Title class="mb-2 text-lg font-bold">
        {t("update.title")}
      </Dialog.Title>
      <Dialog.Description class="mb-4 text-sm text-muted">
        {t("update.available1")}
        <span class="font-semibold text-text">{updater.version}</span>
        {t("update.available2")}
      </Dialog.Description>

      {#if updater.notes}
        <div
          class="mb-4 max-h-40 overflow-y-auto whitespace-pre-wrap rounded-lg border border-border bg-surface-2 p-3 text-xs text-muted"
        >
          {updater.notes}
        </div>
      {/if}

      {#if updater.installing}
        <div class="mb-4">
          <div class="h-2 overflow-hidden rounded-full bg-surface-2">
            <div
              class="h-full rounded-full bg-accent transition-all"
              style="width: {updater.progress}%"
            ></div>
          </div>
          <p class="mt-2 text-center text-xs text-muted">
            {updater.progress < 100
              ? t("update.downloading")(updater.progress)
              : t("update.installing")}
          </p>
        </div>
      {/if}

      <div class="flex justify-end gap-2">
        <button
          onclick={declineUpdate}
          disabled={updater.installing}
          class="rounded-lg px-4 py-2 text-sm text-muted transition-colors hover:bg-surface-2 hover:text-text disabled:opacity-40"
        >
          {t("update.notNow")}
        </button>
        <button
          onclick={installUpdate}
          disabled={updater.installing}
          class="flex items-center gap-2 rounded-lg bg-accent px-4 py-2 text-sm font-semibold text-white transition-colors hover:bg-accent-hover disabled:opacity-40"
        >
          {#if updater.installing}
            <LoaderCircle size={15} class="animate-spin" />
          {:else}
            <Download size={15} />
          {/if}
          {t("update.now")}
        </button>
      </div>
    </Dialog.Content>
  </Dialog.Portal>
</Dialog.Root>
