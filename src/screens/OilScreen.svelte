<script lang="ts">
  import NumericInput from "../components/NumericInput.svelte";
  import TankCard from "../components/TankCard.svelte";
  import SummaryCard from "../components/SummaryCard.svelte";
  import type { CalculatorAppState } from "../state/appState.svelte";

  interface Props {
    appState: CalculatorAppState;
  }

  let { appState }: Props = $props();
</script>

<div class="flex flex-col gap-3">
  <TankCard
    title="Лев.вак"
    level={appState.oilForm.left_vac.level}
    density={appState.oilForm.left_vac.density}
    volumeL={appState.oilResult?.left_vac.volume_l ?? null}
    massKg={appState.oilResult?.left_vac.mass_kg ?? null}
    levelError={appState.oilErrors["left_vac.level_cm"]}
    densityError={appState.oilErrors["left_vac.density"]}
    onLevelChange={(v) => {
      appState.oilForm.left_vac.level = v;
      void appState.recalculateOil();
    }}
    onDensityChange={(v) => {
      appState.oilForm.left_vac.density = v;
      void appState.recalculateOil();
    }}
  />

  <TankCard
    title="Прав.вак"
    level={appState.oilForm.right_vac.level}
    density={appState.oilForm.right_vac.density}
    volumeL={appState.oilResult?.right_vac.volume_l ?? null}
    massKg={appState.oilResult?.right_vac.mass_kg ?? null}
    levelError={appState.oilErrors["right_vac.level_cm"]}
    densityError={appState.oilErrors["right_vac.density"]}
    onLevelChange={(v) => {
      appState.oilForm.right_vac.level = v;
      void appState.recalculateOil();
    }}
    onDensityChange={(v) => {
      appState.oilForm.right_vac.density = v;
      void appState.recalculateOil();
    }}
  />

  <section class="rounded-2xl border border-slate-800/90 bg-slate-900/90 p-3.5 shadow-sm">
    <h2 class="mb-2.5 text-sm font-semibold tracking-wide text-slate-100">Бочки</h2>
    <NumericInput
      label="Количество"
      value={appState.oilForm.barrels_kg}
      unit="кг"
      error={appState.oilErrors["barrels_kg"]}
      onInput={(v) => {
        appState.oilForm.barrels_kg = v;
        void appState.recalculateOil();
      }}
    />
  </section>

  <SummaryCard
    totalVolumeL={appState.oilResult?.total_volume_l ?? null}
    totalMassKg={appState.oilResult?.total_mass_kg ?? null}
    reportKg={appState.oilForm.report_kg}
    reportError={appState.oilErrors["report_kg"]}
    diffKg={appState.oilResult?.diff_kg ?? null}
    onReportChange={(v) => {
      appState.oilForm.report_kg = v;
      void appState.recalculateOil();
    }}
    onSave={() => void appState.saveOilToHistory()}
    onReset={() => void appState.resetOilForm()}
  />
</div>
