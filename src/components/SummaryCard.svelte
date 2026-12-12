<script lang="ts">
  import NumericInput from "./NumericInput.svelte";
  import { formatInteger, formatSignedInteger } from "../utils/numberFormat";

  interface Props {
    totalVolumeL: number | null;
    totalMassKg: number | null;
    reportKg: string;
    reportError?: string;
    diffKg: number | null;
    onReportChange: (value: string) => void;
    onSave: () => void;
    onReset: () => void;
  }

  let {
    totalVolumeL,
    totalMassKg,
    reportKg,
    reportError,
    diffKg,
    onReportChange,
    onSave,
    onReset,
  }: Props = $props();

  let diffTone = $derived.by(() => {
    if (diffKg === null) {
      return "border-slate-800 bg-slate-950/60 text-slate-400";
    }
    if (Math.round(diffKg) === 0) {
      return "border-emerald-500/40 bg-emerald-500/10 text-emerald-300";
    }
    if (diffKg > 0) {
      return "border-sky-500/40 bg-sky-500/10 text-sky-300";
    }
    return "border-amber-500/40 bg-amber-500/10 text-amber-300";
  });
</script>

<section class="rounded-2xl border border-sky-500/30 bg-slate-900 p-4 shadow-md">
  <div class="grid grid-cols-2 gap-3 border-b border-slate-800 pb-3.5">
    <div>
      <div class="text-xs font-medium text-slate-400">Итого объём</div>
      <div class="mt-0.5 text-3xl font-bold tabular-nums text-emerald-400">
        {totalVolumeL !== null ? formatInteger(totalVolumeL) : "—"}
        <span class="text-sm font-medium text-emerald-400/75">л</span>
      </div>
    </div>
    <div>
      <div class="text-xs font-medium text-slate-400">Итого вес</div>
      <div class="mt-0.5 text-3xl font-bold tabular-nums text-rose-400">
        {totalMassKg !== null ? formatInteger(totalMassKg) : "—"}
        <span class="text-sm font-medium text-rose-400/75">кг</span>
      </div>
    </div>
  </div>

  <div class="mt-3.5 grid grid-cols-2 items-end gap-2.5">
    <NumericInput
      label="По отчёту"
      value={reportKg}
      unit="кг"
      placeholder="Не задано"
      error={reportError}
      onInput={onReportChange}
    />
    <div class="flex min-h-11 flex-col justify-center rounded-xl border px-3 py-1.5 {diffTone}">
      <span class="text-[11px] uppercase tracking-wider opacity-80">Разница</span>
      <span class="text-base font-bold tabular-nums">
        {diffKg !== null ? `${formatSignedInteger(diffKg)} кг` : "—"}
      </span>
    </div>
  </div>

  <div class="mt-4 grid grid-cols-3 gap-2.5">
    <button
      type="button"
      onclick={onReset}
      class="min-h-11 rounded-xl border border-slate-700 bg-slate-800/80 px-3 text-sm font-medium text-slate-300 active:scale-[0.98]"
    >
      Сброс
    </button>
    <button
      type="button"
      onclick={onSave}
      class="col-span-2 min-h-11 rounded-xl bg-sky-500 px-4 text-sm font-semibold text-slate-950 shadow-sm active:scale-[0.98]"
    >
      Сохранить в историю
    </button>
  </div>
</section>
