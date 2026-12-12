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
  <div class="mb-2.5 flex items-baseline justify-between gap-2">
    <div class="flex items-baseline gap-2">
      <h2 class="text-sm font-semibold tracking-wide text-slate-100">{title}</h2>
      {#if subtitle}
        <span class="text-xs text-slate-500">{subtitle}</span>
      {/if}
    </div>
    <div class="flex items-center gap-3 text-xs tabular-nums">
      <span class="text-slate-400">
        <strong class="font-semibold text-slate-200">
          {volumeL !== null ? formatDecimal(volumeL, 1) : "—"}
        </strong> л
      </span>
      <span class="text-slate-400">
        <strong class="font-semibold text-sky-400">
          {massKg !== null ? formatDecimal(massKg, 1) : "—"}
        </strong> кг
      </span>
    </div>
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
</section>
