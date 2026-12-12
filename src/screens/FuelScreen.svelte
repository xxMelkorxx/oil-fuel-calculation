<script lang="ts">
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
    title="Танк 1"
    level={appState.fuelForm.tank_1.level}
    density={appState.fuelForm.tank_1.density}
    volumeL={appState.fuelResult?.tank_1.volume_l ?? null}
    massKg={appState.fuelResult?.tank_1.mass_kg ?? null}
    levelError={appState.fuelErrors["tank_1.level_cm"]}
    densityError={appState.fuelErrors["tank_1.density"]}
    onLevelChange={(v) => {
      appState.fuelForm.tank_1.level = v;
      void appState.recalculateFuel();
    }}
    onDensityChange={(v) => {
      appState.fuelForm.tank_1.density = v;
      void appState.recalculateFuel();
    }}
  />

  <TankCard
    title="Танк 2"
    level={appState.fuelForm.tank_2.level}
    density={appState.fuelForm.tank_2.density}
    volumeL={appState.fuelResult?.tank_2.volume_l ?? null}
    massKg={appState.fuelResult?.tank_2.mass_kg ?? null}
    levelError={appState.fuelErrors["tank_2.level_cm"]}
    densityError={appState.fuelErrors["tank_2.density"]}
    onLevelChange={(v) => {
      appState.fuelForm.tank_2.level = v;
      void appState.recalculateFuel();
    }}
    onDensityChange={(v) => {
      appState.fuelForm.tank_2.density = v;
      void appState.recalculateFuel();
    }}
  />

  <TankCard
    title="Танк 3"
    level={appState.fuelForm.tank_3.level}
    density={appState.fuelForm.tank_3.density}
    volumeL={appState.fuelResult?.tank_3.volume_l ?? null}
    massKg={appState.fuelResult?.tank_3.mass_kg ?? null}
    levelError={appState.fuelErrors["tank_3.level_cm"]}
    densityError={appState.fuelErrors["tank_3.density"]}
    onLevelChange={(v) => {
      appState.fuelForm.tank_3.level = v;
      void appState.recalculateFuel();
    }}
    onDensityChange={(v) => {
      appState.fuelForm.tank_3.density = v;
      void appState.recalculateFuel();
    }}
  />

  <TankCard
    title="Низ"
    subtitle="× 11.8 л/см"
    level={appState.fuelForm.tank_bottom.level}
    density={appState.fuelForm.tank_bottom.density}
    volumeL={appState.fuelResult?.tank_bottom.volume_l ?? null}
    massKg={appState.fuelResult?.tank_bottom.mass_kg ?? null}
    levelError={appState.fuelErrors["tank_bottom.level_cm"]}
    densityError={appState.fuelErrors["tank_bottom.density"]}
    onLevelChange={(v) => {
      appState.fuelForm.tank_bottom.level = v;
      void appState.recalculateFuel();
    }}
    onDensityChange={(v) => {
      appState.fuelForm.tank_bottom.density = v;
      void appState.recalculateFuel();
    }}
  />

  <SummaryCard
    totalVolumeL={appState.fuelResult?.total_volume_l ?? null}
    totalMassKg={appState.fuelResult?.total_mass_kg ?? null}
    reportKg={appState.fuelForm.report_kg}
    reportError={appState.fuelErrors["report_kg"]}
    diffKg={appState.fuelResult?.diff_kg ?? null}
    onReportChange={(v) => {
      appState.fuelForm.report_kg = v;
      void appState.recalculateFuel();
    }}
    onSave={() => void appState.saveFuelToHistory()}
    onReset={() => void appState.resetFuelForm()}
  />
</div>
