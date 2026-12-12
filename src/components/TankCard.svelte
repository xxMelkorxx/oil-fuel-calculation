<script lang="ts">
  import NumericInput from "./NumericInput.svelte";
  import { formatDecimal } from "../utils/numberFormat";

  interface Props {
    title: string;
    subtitle?: string;
    level: string;
    density: string;
    volumeL: number | null;
    massKg: number | null;
    levelError?: string;
    densityError?: string;
    onLevelChange: (value: string) => void;
    onDensityChange: (value: string) => void;
  }

  let {
    title,
    subtitle,
    level,
    density,
    volumeL,
    massKg,
    levelError,
    densityError,
    onLevelChange,
    onDensityChange,
  }: Props = $props();
</script>

<section class="rounded-2xl border border-slate-800/90 bg-slate-900/90 p-3.5 shadow-sm">
  <div class="mb-2.5 flex items-baseline gap-2">
    <h2 class="text-base font-semibold tracking-wide text-slate-100">{title}</h2>
    {#if subtitle}
      <span class="text-xs text-slate-500">{subtitle}</span>
    {/if}
  </div>

  <div class="grid grid-cols-2 gap-2.5">
    <NumericInput
      label="Взлив"
      value={level}
      unit="см"
      error={levelError}
      onInput={onLevelChange}
    />
    <NumericInput
      label="Уд. вес"
      value={density}
      placeholder="0.833"
      error={densityError}
      onInput={onDensityChange}
    />
  </div>

  <div class="mt-3 grid grid-cols-2 gap-2.5 rounded-xl bg-slate-950/70 px-3 py-2.5">
    <div>
      <div class="text-[11px] font-medium uppercase tracking-wider text-slate-500">Объём</div>
      <div class="mt-0.5 text-lg font-bold tabular-nums text-emerald-400">
        {volumeL !== null ? formatDecimal(volumeL, 1) : "—"}
        <span class="text-xs font-medium text-emerald-400/70">л</span>
      </div>
    </div>
    <div>
      <div class="text-[11px] font-medium uppercase tracking-wider text-slate-500">Вес</div>
      <div class="mt-0.5 text-lg font-bold tabular-nums text-rose-400">
        {massKg !== null ? formatDecimal(massKg, 1) : "—"}
        <span class="text-xs font-medium text-rose-400/70">кг</span>
      </div>
    </div>
  </div>
</section>
