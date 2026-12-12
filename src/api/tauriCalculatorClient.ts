import { invoke } from "@tauri-apps/api/core";
import type { CalculatorClient } from "./calculatorClient";
import type {
  DensityPresets,
  FuelCalculationInput,
  FuelCalculationResult,
  HistoryEntry,
  HistoryPayload,
  OilCalculationInput,
  OilCalculationResult,
  ReceiverCalculationInput,
  ReceiverCalculationResult,
  WorkspaceDraft,
} from "../models/calculator";

/** Tauri IPC implementation of the CalculatorClient interface. */
export class TauriCalculatorClient implements CalculatorClient {
  /** Executes fuel tank calculation via Tauri command. */
  computeFuel(input: FuelCalculationInput): Promise<FuelCalculationResult> {
    return invoke<FuelCalculationResult>("compute_fuel", { input });
  }

  /** Executes oil calculation via Tauri command. */
  computeOil(input: OilCalculationInput): Promise<OilCalculationResult> {
    return invoke<OilCalculationResult>("compute_oil", { input });
  }

  /** Executes receiver intake calculation via Tauri command. */
  computeReceiver(input: ReceiverCalculationInput): Promise<ReceiverCalculationResult> {
    return invoke<ReceiverCalculationResult>("compute_receiver", { input });
  }

  /** Lists persisted calculation history via Tauri command. */
  listHistory(): Promise<HistoryEntry[]> {
    return invoke<HistoryEntry[]>("list_history");
  }

  /** Saves a calculation snapshot via Tauri command. */
  saveHistory(payload: HistoryPayload): Promise<HistoryEntry> {
    return invoke<HistoryEntry>("save_history", { payload });
  }

  /** Deletes a history entry via Tauri command. */
  deleteHistory(id: string): Promise<void> {
    return invoke<void>("delete_history", { id });
  }

  /** Loads density presets via Tauri command. */
  loadPresets(): Promise<DensityPresets> {
    return invoke<DensityPresets>("load_presets");
  }

  /** Persists density presets via Tauri command. */
  savePresets(presets: DensityPresets): Promise<void> {
    return invoke<void>("save_presets", { presets });
  }

  /** Loads cached workspace draft via Tauri command. */
  loadDraft(): Promise<WorkspaceDraft> {
    return invoke<WorkspaceDraft>("load_draft");
  }

  /** Persists cached workspace draft via Tauri command. */
  saveDraft(draft: WorkspaceDraft): Promise<void> {
    return invoke<void>("save_draft", { draft });
  }
}
