<script lang="ts">
  import type { AppTab } from "../models/calculator";

  interface Props {
    open: boolean;
    activeTab: AppTab;
    historyCount: number;
    onSelect: (tab: AppTab) => void;
    onClose: () => void;
  }

  let { open, activeTab, historyCount, onSelect, onClose }: Props = $props();

  const items: { id: AppTab; label: string; hint: string }[] = [
    { id: "fuel", label: "Топливо", hint: "Танки 1–3 и Низ" },
    { id: "oil", label: "Масло", hint: "Лев.вак и Прав.вак" },
    { id: "receiver", label: "Приёмник", hint: "Расчёт взлива при приёмке" },
    { id: "history", label: "История", hint: "Сохранённые замеры" },
  ];

  function handleSelect(tab: AppTab): void {
    onSelect(tab);
    onClose();
  }
</script>

{#if open}
  <div class="fixed inset-0 z-40 flex">
    <button
      type="button"
      aria-label="Закрыть меню"
      onclick={onClose}
      class="fixed inset-0 bg-slate-950/75 backdrop-blur-xs"
    ></button>

    <aside
      class="relative z-10 flex h-full w-72 max-w-[82vw] flex-col border-r border-slate-800 bg-slate-900 shadow-2xl pb-[env(safe-area-inset-bottom)] pt-[env(safe-area-inset-top)]"
    >
      <div class="flex items-center justify-between border-b border-slate-800 px-4 py-3.5">
        <div>
          <div class="text-base font-semibold text-slate-100">Калькулятор ГСМ</div>
          <div class="text-xs text-slate-400">Разделы расчёта</div>
        </div>
        <button
          type="button"
          aria-label="Закрыть меню"
          onclick={onClose}
          class="flex h-10 w-10 items-center justify-center rounded-xl text-slate-400 active:bg-slate-800 active:text-slate-100"
        >
          <svg class="h-5 w-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <path stroke-linecap="round" stroke-linejoin="round" d="M6 18L18 6M6 6l12 12" />
          </svg>
        </button>
      </div>

      <nav class="flex flex-1 flex-col gap-2 p-3">
        {#each items as item (item.id)}
          {@const active = activeTab === item.id}
          <button
            type="button"
            onclick={() => handleSelect(item.id)}
            class="flex min-h-13 w-full items-center justify-between rounded-xl border px-3.5 py-2.5 text-left transition-colors active:scale-[0.99] {active
              ? 'border-sky-500/50 bg-sky-500/15 text-sky-300'
              : 'border-slate-800 bg-slate-950/50 text-slate-200'}"
          >
            <div>
              <div class="text-sm font-semibold">{item.label}</div>
              <div class="text-xs {active ? 'text-sky-300/75' : 'text-slate-500'}">
                {item.hint}
              </div>
            </div>
            {#if item.id === "history" && historyCount > 0}
              <span
                class="rounded-full px-2 py-0.5 text-xs font-semibold tabular-nums {active
                  ? 'bg-sky-500/25 text-sky-200'
                  : 'bg-slate-800 text-slate-300'}"
              >
                {historyCount}
              </span>
            {/if}
          </button>
        {/each}
      </nav>
    </aside>
  </div>
{/if}
