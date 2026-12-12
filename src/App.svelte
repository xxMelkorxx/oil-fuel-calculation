<script lang="ts">
  import { onMount } from "svelte";
  import { TauriCalculatorClient } from "./api/tauriCalculatorClient";
  import BottomNav from "./components/BottomNav.svelte";
  import FuelScreen from "./screens/FuelScreen.svelte";
  import HistoryScreen from "./screens/HistoryScreen.svelte";
  import OilScreen from "./screens/OilScreen.svelte";
  import ReceiverScreen from "./screens/ReceiverScreen.svelte";
  import { CalculatorAppState } from "./state/appState.svelte";

  const appState = new CalculatorAppState(new TauriCalculatorClient());

  const screenTitle = $derived.by(() => {
    switch (appState.activeTab) {
      case "fuel":
        return "Расчёт топлива";
      case "oil":
        return "Расчёт масла";
      case "receiver":
        return "Приёмник топлива";
      case "history":
        return "История расчётов";
    }
  });

  onMount(() => {
    void appState.initialize();
  });
</script>

<div class="flex min-h-screen flex-col bg-slate-950 text-slate-100">
  <header
    class="sticky top-0 z-10 border-b border-slate-800/80 bg-slate-950/90 px-4 pb-3 pt-[calc(0.75rem+env(safe-area-inset-top))] backdrop-blur-md"
  >
    <div class="mx-auto flex max-w-lg items-center justify-between">
      <h1 class="text-base font-semibold tracking-tight text-slate-100">{screenTitle}</h1>
      <span class="rounded-full bg-slate-900 px-2.5 py-0.5 text-[11px] font-medium text-slate-400">
        Офлайн
      </span>
    </div>
  </header>

  <main class="mx-auto w-full max-w-lg flex-1 px-3.5 pb-[calc(5.5rem+env(safe-area-inset-bottom))] pt-3.5">
    {#if appState.activeTab === "fuel"}
      <FuelScreen {appState} />
    {:else if appState.activeTab === "oil"}
      <OilScreen {appState} />
    {:else if appState.activeTab === "receiver"}
      <ReceiverScreen {appState} />
    {:else}
      <HistoryScreen {appState} />
    {/if}
  </main>

  {#if appState.toastMessage}
    <div
      class="pointer-events-none fixed inset-x-0 bottom-[calc(4.5rem+env(safe-area-inset-bottom))] z-30 flex justify-center px-4"
    >
      <div
        class="rounded-full border border-slate-700 bg-slate-900/95 px-4 py-2 text-xs font-medium text-slate-100 shadow-lg"
      >
        {appState.toastMessage}
      </div>
    </div>
  {/if}

  <BottomNav
    activeTab={appState.activeTab}
    historyCount={appState.history.length}
    onSelect={(tab) => {
      appState.activeTab = tab;
    }}
  />
</div>
