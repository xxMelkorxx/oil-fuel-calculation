<script lang="ts">
  import type { AppTab } from "../models/calculator";

  interface Props {
    activeTab: AppTab;
    historyCount: number;
    onSelect: (tab: AppTab) => void;
  }

  let { activeTab, historyCount, onSelect }: Props = $props();

  const items: { id: AppTab; label: string }[] = [
    { id: "fuel", label: "Топливо" },
    { id: "oil", label: "Масло" },
    { id: "receiver", label: "Приёмник" },
    { id: "history", label: "История" },
  ];
</script>

<nav
  class="fixed inset-x-0 bottom-0 z-20 border-t border-slate-800/90 bg-slate-950/95 backdrop-blur-md pb-[env(safe-area-inset-bottom)]"
>
  <div class="mx-auto grid max-w-lg grid-cols-4">
    {#each items as item (item.id)}
      {@const active = activeTab === item.id}
      <button
        type="button"
        onclick={() => onSelect(item.id)}
        class="relative flex min-h-14 flex-col items-center justify-center gap-0.5 text-xs font-medium transition-colors {active
          ? 'text-sky-400'
          : 'text-slate-400'}"
      >
        {#if active}
          <span class="absolute top-0 h-0.5 w-10 rounded-full bg-sky-400"></span>
        {/if}
        <span>{item.label}</span>
        {#if item.id === "history" && historyCount > 0}
          <span class="text-[10px] tabular-nums text-slate-500">{historyCount}</span>
        {/if}
      </button>
    {/each}
  </div>
</nav>
