<script lang="ts">
  import { fly } from "svelte/transition";
  import { toasts, removeToast } from "../state.svelte";
  import { X } from "lucide-svelte";

  const styles: Record<string, string> = {
    info: "border-border bg-surface-2 text-text",
    success: "border-ok/40 bg-ok/10 text-ok",
    warn: "border-warn/40 bg-warn/10 text-warn",
    error: "border-accent/40 bg-accent/10 text-accent",
  };
</script>

<div class="pointer-events-none fixed bottom-4 right-4 z-50 flex w-96 flex-col gap-2">
  {#each toasts as toast (toast.id)}
    <div
      in:fly={{ x: 80, duration: 200 }}
      out:fly={{ x: 80, duration: 150 }}
      class="pointer-events-auto flex items-start gap-2 rounded-lg border px-4 py-3 text-sm shadow-lg {styles[
        toast.kind
      ]}"
    >
      <span class="flex-1">{toast.message}</span>
      <button
        onclick={() => removeToast(toast.id)}
        class="opacity-60 transition-opacity hover:opacity-100"
        aria-label="Fechar"
      >
        <X size={16} />
      </button>
    </div>
  {/each}
</div>
