/** Input measurement for a single calibrated tank. */
export interface TankMeasurementInput {
  level_cm: number;
  density: number;
}

/** Computed volume and mass for a single tank. */
export interface TankMeasurementResult {
  volume_l: number;
  mass_kg: number;
}

/** Input payload for fuel calculation across all four tanks. */
export interface FuelCalculationInput {
  tank_1: TankMeasurementInput;
  tank_2: TankMeasurementInput;
  tank_3: TankMeasurementInput;
  tank_bottom: TankMeasurementInput;
  report_kg: number | null;
}

/** Output result for fuel calculation. */
export interface FuelCalculationResult {
  tank_1: TankMeasurementResult;
  tank_2: TankMeasurementResult;
  tank_3: TankMeasurementResult;
  tank_bottom: TankMeasurementResult;
  total_volume_l: number;
  total_mass_kg: number;
  diff_kg: number | null;
}

/** Input payload for oil calculation across vacuum tanks and barrels. */
export interface OilCalculationInput {
  left_vac: TankMeasurementInput;
  right_vac: TankMeasurementInput;
  barrels_kg: number;
  report_kg: number | null;
}

/** Output result for oil calculation. */
export interface OilCalculationResult {
  left_vac: TankMeasurementResult;
  right_vac: TankMeasurementResult;
  barrels_kg: number;
  total_volume_l: number;
  total_mass_kg: number;
  diff_kg: number | null;
}

/** Input payload for fuel receiver intake calculation. */
export interface ReceiverCalculationInput {
  current_level_cm: number;
  incoming_kg: number;
  incoming_density: number;
}

/** Output result for fuel receiver intake calculation. */
export interface ReceiverCalculationResult {
  current_volume_l: number;
  incoming_volume_l: number;
  total_volume_l: number;
  result_level_cm: number;
}

/** Persisted default densities for quick data entry. */
export interface DensityPresets {
  fuel_tank_1: number;
  fuel_tank_2: number;
  fuel_tank_3: number;
  fuel_tank_bottom: number;
  oil_left_vac: number;
  oil_right_vac: number;
  receiver_density: number;
}

/** Tagged payload stored inside a calculation history entry. */
export type HistoryPayload =
  | {
      kind: "fuel";
      input: FuelCalculationInput;
      result: FuelCalculationResult;
    }
  | {
      kind: "oil";
      input: OilCalculationInput;
      result: OilCalculationResult;
    }
  | {
      kind: "receiver";
      input: ReceiverCalculationInput;
      result: ReceiverCalculationResult;
    };

/** Persisted snapshot of a completed calculation. */
export interface HistoryEntry {
  id: string;
  timestamp_ms: number;
  payload: HistoryPayload;
}

/** Field-scoped validation error descriptor. */
export interface FieldError {
  field: string;
  message: string;
}

/** Structured error returned by backend IPC commands. */
export interface CommandErrorDto {
  kind: "validation" | "storage" | string;
  message: string;
  fields: FieldError[];
}

/** Active navigation tab identifier. */
export type AppTab = "fuel" | "oil" | "receiver" | "history";

/** Persisted editable string fields for a single tank row. */
export interface TankDraft {
  level: string;
  density: string;
}

/** Persisted draft state for the fuel screen. */
export interface FuelDraft {
  tank_1: TankDraft;
  tank_2: TankDraft;
  tank_3: TankDraft;
  tank_bottom: TankDraft;
  report_kg: string;
}

/** Persisted draft state for the oil screen. */
export interface OilDraft {
  left_vac: TankDraft;
  right_vac: TankDraft;
  barrels_kg: string;
  report_kg: string;
}

/** Persisted draft state for the receiver screen. */
export interface ReceiverDraft {
  current_level_cm: string;
  incoming_kg: string;
  incoming_density: string;
}

/** Cached workspace draft restored across app launches. */
export interface WorkspaceDraft {
  active_tab: AppTab;
  fuel: FuelDraft;
  oil: OilDraft;
  receiver: ReceiverDraft;
  initialized: boolean;
}
