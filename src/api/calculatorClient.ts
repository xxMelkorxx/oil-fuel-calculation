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

/** Abstract IPC client contract for calculator computations and local persistence. */
export interface CalculatorClient {
  /** Executes fuel tank calculation on the backend. */
  computeFuel(input: FuelCalculationInput): Promise<FuelCalculationResult>;

  /** Executes oil tank and barrel calculation on the backend. */
  computeOil(input: OilCalculationInput): Promise<OilCalculationResult>;

  /** Executes receiver intake calculation on the backend. */
  computeReceiver(input: ReceiverCalculationInput): Promise<ReceiverCalculationResult>;

  /** Fetches all saved calculation history entries ordered newest first. */
  listHistory(): Promise<HistoryEntry[]>;

  /** Persists a new calculation snapshot in local history. */
  saveHistory(payload: HistoryPayload): Promise<HistoryEntry>;

  /** Deletes a saved history entry by identifier. */
  deleteHistory(id: string): Promise<void>;

  /** Loads saved default density presets. */
  loadPresets(): Promise<DensityPresets>;

  /** Saves updated default density presets. */
  savePresets(presets: DensityPresets): Promise<void>;

  /** Loads cached workspace draft state. */
  loadDraft(): Promise<WorkspaceDraft>;

  /** Persists cached workspace draft state. */
  saveDraft(draft: WorkspaceDraft): Promise<void>;
}
