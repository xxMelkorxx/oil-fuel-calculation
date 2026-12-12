<script lang="ts">
  import NumericInput from "../components/NumericInput.svelte";
  import type { CalculatorAppState } from "../state/appState.svelte";
  import { formatDecimal, formatInteger } from "../utils/numberFormat";

  interface Props {
    appState: CalculatorAppState;
  }

  let { appState }: Props = $props();
</script>

<div class="flex flex-col gap-3">
  <section class="rounded-2xl border border-slate-800/90 bg-slate-900/90 p-3.5 shadow-sm">
    <div class="mb-2.5 flex items-baseline justify-between">
      <h2 class="text-base font-semibold text-slate-100">Груз в наличии</h2>
      <span class="text-sm tabular-nums text-slate-400">
        Объём:
        <strong class="text-base font-bold text-emerald-400">
          {appState.receiverResult ? formatDecimal(appState.receiverResult.current_volume_l, 1) : "—"}
        </strong> <span class="text-emerald-400/75">л</span>
      </span>
    </div>
    <NumericInput
      label="Текущий взлив"
      value={appState.receiverForm.current_level_cm}
      unit="см"
      error={appState.receiverErrors["current_level_cm"]}
      onInput={(v) => {
        appState.receiverForm.current_level_cm = v;
        void appState.recalculateReceiver();
      }}
    />
  </section>

  <section class="rounded-2xl border border-slate-800/90 bg-slate-900/90 p-3.5 shadow-sm">
    <div class="mb-2.5 flex items-baseline justify-between">
      <h2 class="text-base font-semibold text-slate-100">Принимаемый груз</h2>
      <span class="text-sm tabular-nums text-slate-400">
        Объём:
        <strong class="text-base font-bold text-emerald-400">
          {appState.receiverResult
            ? formatDecimal(appState.receiverResult.incoming_volume_l, 1)
            : "—"}
        </strong> <span class="text-emerald-400/75">л</span>
      </span>
    </div>
    <div class="grid grid-cols-2 gap-2.5">
      <NumericInput
        label="Количество"
        value={appState.receiverForm.incoming_kg}
        unit="кг"
        error={appState.receiverErrors["incoming_kg"]}
        onInput={(v) => {
          appState.receiverForm.incoming_kg = v;
          void appState.recalculateReceiver();
        }}
      />
      <NumericInput
        label="Уд. вес"
        value={appState.receiverForm.incoming_density}
        placeholder="0.833"
        error={appState.receiverErrors["incoming_density"]}
        onInput={(v) => {
          appState.receiverForm.incoming_density = v;
          void appState.recalculateReceiver();
        }}
      />
    </div>
  </section>

  <section class="rounded-2xl border border-sky-500/30 bg-slate-900 p-4 shadow-md">
    <div class="grid grid-cols-2 gap-3">
      <div>
        <div class="text-xs font-medium text-slate-400">Итого объём</div>
        <div class="mt-1 text-3xl font-bold tabular-nums text-emerald-400">
          {appState.receiverResult ? formatInteger(appState.receiverResult.total_volume_l) : "—"}
          <span class="text-sm font-medium text-emerald-400/75">л</span>
        </div>
      </div>
      <div>
        <div class="text-xs font-medium text-slate-400">Итого взлив</div>
        <div class="mt-1 text-3xl font-bold tabular-nums text-sky-400">
          {appState.receiverResult ? formatDecimal(appState.receiverResult.result_level_cm, 1) : "—"}
          <span class="text-sm font-medium text-sky-400/75">см</span>
        </div>
      </div>
    </div>

    <div class="mt-4 grid grid-cols-3 gap-2.5">
      <button
        type="button"
        onclick={() => void appState.resetReceiverForm()}
        class="min-h-11 rounded-xl border border-slate-700 bg-slate-800/80 px-3 text-sm font-medium text-slate-300 active:scale-[0.98]"
      >
        Сброс
      </button>
      <button
        type="button"
        onclick={() => void appState.saveReceiverToHistory()}
        class="col-span-2 min-h-11 rounded-xl bg-sky-500 px-4 text-sm font-semibold text-slate-950 shadow-sm active:scale-[0.98]"
      >
        Сохранить в историю
      </button>
    </div>
  </section>
</div>
