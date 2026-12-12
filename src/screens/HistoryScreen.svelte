<script lang="ts">
  import type { HistoryEntry } from "../models/calculator";
  import type { CalculatorAppState } from "../state/appState.svelte";
  import {
    formatDecimal,
    formatInteger,
    formatSignedInteger,
    formatTimestamp,
  } from "../utils/numberFormat";

  interface Props {
    appState: CalculatorAppState;
  }

  let { appState }: Props = $props();

  function kindLabel(entry: HistoryEntry): string {
    if (entry.payload.kind === "fuel") {
      return "Топливо";
    }
    if (entry.payload.kind === "oil") {
      return "Масло";
    }
    return "Приёмник";
  }

  function badgeTone(entry: HistoryEntry): string {
    if (entry.payload.kind === "fuel") {
      return "bg-sky-500/15 text-sky-300 border-sky-500/30";
    }
    if (entry.payload.kind === "oil") {
      return "bg-amber-500/15 text-amber-300 border-amber-500/30";
    }
    return "bg-emerald-500/15 text-emerald-300 border-emerald-500/30";
  }
</script>

{#if appState.history.length === 0}
  <div
    class="rounded-2xl border border-dashed border-slate-800 bg-slate-900/50 px-6 py-12 text-center"
  >
    <p class="text-sm font-medium text-slate-300">История пока пуста</p>
    <p class="mt-1 text-xs text-slate-500">
      Нажмите «Сохранить в историю» на любом экране расчёта.
    </p>
  </div>
{:else}
  <div class="flex flex-col gap-3">
    {#each appState.history as entry (entry.id)}
      <article class="rounded-2xl border border-slate-800/90 bg-slate-900/90 p-3.5 shadow-sm">
        <div class="flex items-center justify-between gap-2">
          <span class="rounded-lg border px-2 py-0.5 text-xs font-semibold {badgeTone(entry)}">
            {kindLabel(entry)}
          </span>
          <span class="text-xs tabular-nums text-slate-500">
            {formatTimestamp(entry.timestamp_ms)}
          </span>
        </div>

        <div class="mt-2.5 flex flex-wrap items-baseline gap-x-4 gap-y-1 text-base tabular-nums">
          {#if entry.payload.kind === "fuel" || entry.payload.kind === "oil"}
            <span class="text-emerald-400">
              Объём: <strong>{formatInteger(entry.payload.result.total_volume_l)} л</strong>
            </span>
            <span class="text-rose-400">
              Вес: <strong>{formatInteger(entry.payload.result.total_mass_kg)} кг</strong>
            </span>
            {#if entry.payload.result.diff_kg !== null}
              <span class="text-sm text-slate-400">
                Разница: <strong>{formatSignedInteger(entry.payload.result.diff_kg)} кг</strong>
              </span>
            {/if}
          {:else}
            <span class="text-emerald-400">
              Итого: <strong>{formatInteger(entry.payload.result.total_volume_l)} л</strong>
            </span>
            <span class="text-sky-400">
              Взлив: <strong>{formatDecimal(entry.payload.result.result_level_cm, 1)} см</strong>
            </span>
          {/if}
        </div>

        <div class="mt-3 flex gap-2">
          <button
            type="button"
            onclick={() => void appState.openHistoryEntry(entry)}
            class="min-h-10 flex-1 rounded-xl border border-slate-700 bg-slate-800/80 text-xs font-medium text-slate-200 active:scale-[0.98]"
          >
            Открыть
          </button>
          <button
            type="button"
            onclick={() => void appState.deleteHistoryEntry(entry.id)}
            class="min-h-10 rounded-xl border border-rose-500/30 bg-rose-500/10 px-3.5 text-xs font-medium text-rose-300 active:scale-[0.98]"
          >
            Удалить
          </button>
        </div>
      </article>
    {/each}
  </div>
{/if}
