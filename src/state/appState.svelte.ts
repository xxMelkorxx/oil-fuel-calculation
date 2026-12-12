import type { CalculatorClient } from "../api/calculatorClient";
import type {
  AppTab,
  CommandErrorDto,
  DensityPresets,
  FuelCalculationInput,
  FuelCalculationResult,
  HistoryEntry,
  OilCalculationInput,
  OilCalculationResult,
  ReceiverCalculationInput,
  ReceiverCalculationResult,
  WorkspaceDraft,
} from "../models/calculator";
import { parseNumericText, parseOptionalNumericText } from "../utils/numberFormat";

/** Editable string inputs for a single tank row. */
export interface TankFormFields {
  level: string;
  density: string;
}

/** Editable string inputs for the fuel calculation screen. */
export interface FuelFormState {
  tank_1: TankFormFields;
  tank_2: TankFormFields;
  tank_3: TankFormFields;
  tank_bottom: TankFormFields;
  report_kg: string;
}

/** Editable string inputs for the oil calculation screen. */
export interface OilFormState {
  left_vac: TankFormFields;
  right_vac: TankFormFields;
  barrels_kg: string;
  report_kg: string;
}

/** Editable string inputs for the receiver calculation screen. */
export interface ReceiverFormState {
  current_level_cm: string;
  incoming_kg: string;
  incoming_density: string;
}

/** Reactive application state coordinating all screens and IPC interactions. */
export class CalculatorAppState {
  activeTab = $state<AppTab>("fuel");
  toastMessage = $state<string | null>(null);

  fuelForm = $state<FuelFormState>({
    tank_1: { level: "", density: "0.833" },
    tank_2: { level: "", density: "0.833" },
    tank_3: { level: "", density: "0.834" },
    tank_bottom: { level: "", density: "0.835" },
    report_kg: "",
  });
  fuelResult = $state<FuelCalculationResult | null>(null);
  fuelErrors = $state<Record<string, string>>({});

  oilForm = $state<OilFormState>({
    left_vac: { level: "", density: "0.91" },
    right_vac: { level: "", density: "0.91" },
    barrels_kg: "",
    report_kg: "",
  });
  oilResult = $state<OilCalculationResult | null>(null);
  oilErrors = $state<Record<string, string>>({});

  receiverForm = $state<ReceiverFormState>({
    current_level_cm: "",
    incoming_kg: "",
    incoming_density: "0.833",
  });
  receiverResult = $state<ReceiverCalculationResult | null>(null);
  receiverErrors = $state<Record<string, string>>({});

  history = $state<HistoryEntry[]>([]);
  presets = $state<DensityPresets>({
    fuel_tank_1: 0.833,
    fuel_tank_2: 0.833,
    fuel_tank_3: 0.834,
    fuel_tank_bottom: 0.835,
    oil_left_vac: 0.91,
    oil_right_vac: 0.91,
    receiver_density: 0.833,
  });

  private readonly client: CalculatorClient;
  private toastTimer: ReturnType<typeof setTimeout> | null = null;
  private draftTimer: ReturnType<typeof setTimeout> | null = null;

  /** Creates a reactive state instance backed by the provided IPC client. */
  constructor(client: CalculatorClient) {
    this.client = client;
  }

  /** Loads persisted presets, cached draft, and calculation history on startup. */
  async initialize(): Promise<void> {
    try {
      const [loadedPresets, loadedHistory, loadedDraft] = await Promise.all([
        this.client.loadPresets(),
        this.client.listHistory(),
        this.client.loadDraft(),
      ]);
      this.presets = loadedPresets;
      this.history = loadedHistory;
      if (loadedDraft.initialized) {
        this.applyDraft(loadedDraft);
      } else {
        this.applyPresetsToForms(loadedPresets);
      }
    } catch {
      this.showToast("Режим предпросмотра без Tauri");
    }
    await Promise.all([
      this.recalculateFuel(false),
      this.recalculateOil(false),
      this.recalculateReceiver(false),
    ]);
  }

  /** Switches the active navigation tab and persists the cached draft. */
  setActiveTab(tab: AppTab): void {
    this.activeTab = tab;
    this.scheduleDraftSave();
  }

  /** Recomputes fuel results from the current form values. */
  async recalculateFuel(persist = true): Promise<void> {
    if (persist) {
      this.scheduleDraftSave();
    }
    const parsed = this.parseFuelForm();
    if ("errors" in parsed) {
      this.fuelErrors = parsed.errors;
      this.fuelResult = null;
      return;
    }

    try {
      this.fuelResult = await this.client.computeFuel(parsed.input);
      this.fuelErrors = {};
      void this.syncDensityPresets();
    } catch (error) {
      this.fuelErrors = extractFieldErrors(error);
      this.fuelResult = null;
    }
  }

  /** Recomputes oil results from the current form values. */
  async recalculateOil(persist = true): Promise<void> {
    if (persist) {
      this.scheduleDraftSave();
    }
    const parsed = this.parseOilForm();
    if ("errors" in parsed) {
      this.oilErrors = parsed.errors;
      this.oilResult = null;
      return;
    }

    try {
      this.oilResult = await this.client.computeOil(parsed.input);
      this.oilErrors = {};
      void this.syncDensityPresets();
    } catch (error) {
      this.oilErrors = extractFieldErrors(error);
      this.oilResult = null;
    }
  }

  /** Recomputes receiver intake results from the current form values. */
  async recalculateReceiver(persist = true): Promise<void> {
    if (persist) {
      this.scheduleDraftSave();
    }
    const parsed = this.parseReceiverForm();
    if ("errors" in parsed) {
      this.receiverErrors = parsed.errors;
      this.receiverResult = null;
      return;
    }

    try {
      this.receiverResult = await this.client.computeReceiver(parsed.input);
      this.receiverErrors = {};
      void this.syncDensityPresets();
    } catch (error) {
      this.receiverErrors = extractFieldErrors(error);
      this.receiverResult = null;
    }
  }

  /** Saves the current fuel calculation snapshot to local history. */
  async saveFuelToHistory(): Promise<void> {
    const parsed = this.parseFuelForm();
    if ("errors" in parsed || !this.fuelResult) {
      this.showToast("Исправьте ошибки перед сохранением");
      return;
    }
    try {
      const saved = await this.client.saveHistory({
        kind: "fuel",
        input: parsed.input,
        result: this.fuelResult,
      });
      this.history = [saved, ...this.history.filter((e) => e.id !== saved.id)];
      this.showToast("Расчёт топлива сохранён");
    } catch {
      this.showToast("Не удалось сохранить расчёт");
    }
  }

  /** Saves the current oil calculation snapshot to local history. */
  async saveOilToHistory(): Promise<void> {
    const parsed = this.parseOilForm();
    if ("errors" in parsed || !this.oilResult) {
      this.showToast("Исправьте ошибки перед сохранением");
      return;
    }
    try {
      const saved = await this.client.saveHistory({
        kind: "oil",
        input: parsed.input,
        result: this.oilResult,
      });
      this.history = [saved, ...this.history.filter((e) => e.id !== saved.id)];
      this.showToast("Расчёт масла сохранён");
    } catch {
      this.showToast("Не удалось сохранить расчёт");
    }
  }

  /** Saves the current receiver calculation snapshot to local history. */
  async saveReceiverToHistory(): Promise<void> {
    const parsed = this.parseReceiverForm();
    if ("errors" in parsed || !this.receiverResult) {
      this.showToast("Исправьте ошибки перед сохранением");
      return;
    }
    try {
      const saved = await this.client.saveHistory({
        kind: "receiver",
        input: parsed.input,
        result: this.receiverResult,
      });
      this.history = [saved, ...this.history.filter((e) => e.id !== saved.id)];
      this.showToast("Расчёт приёмника сохранён");
    } catch {
      this.showToast("Не удалось сохранить расчёт");
    }
  }

  /** Loads a saved history entry back into its corresponding calculator screen. */
  async openHistoryEntry(entry: HistoryEntry): Promise<void> {
    const payload = entry.payload;
    if (payload.kind === "fuel") {
      this.fuelForm = {
        tank_1: toTankStrings(payload.input.tank_1),
        tank_2: toTankStrings(payload.input.tank_2),
        tank_3: toTankStrings(payload.input.tank_3),
        tank_bottom: toTankStrings(payload.input.tank_bottom),
        report_kg: payload.input.report_kg === null ? "" : String(payload.input.report_kg),
      };
      this.activeTab = "fuel";
      await this.recalculateFuel();
      return;
    }
    if (payload.kind === "oil") {
      this.oilForm = {
        left_vac: toTankStrings(payload.input.left_vac),
        right_vac: toTankStrings(payload.input.right_vac),
        barrels_kg: payload.input.barrels_kg === 0 ? "" : String(payload.input.barrels_kg),
        report_kg: payload.input.report_kg === null ? "" : String(payload.input.report_kg),
      };
      this.activeTab = "oil";
      await this.recalculateOil();
      return;
    }
    this.receiverForm = {
      current_level_cm: String(payload.input.current_level_cm),
      incoming_kg: String(payload.input.incoming_kg),
      incoming_density: String(payload.input.incoming_density),
    };
    this.activeTab = "receiver";
    await this.recalculateReceiver();
  }

  /** Removes a history entry by identifier from storage and memory. */
  async deleteHistoryEntry(id: string): Promise<void> {
    try {
      await this.client.deleteHistory(id);
      this.history = this.history.filter((entry) => entry.id !== id);
      this.showToast("Запись удалена");
    } catch {
      this.showToast("Не удалось удалить запись");
    }
  }

  /** Resets fuel sounding levels while preserving saved density presets. */
  async resetFuelForm(): Promise<void> {
    this.fuelForm = {
      tank_1: { level: "", density: String(this.presets.fuel_tank_1) },
      tank_2: { level: "", density: String(this.presets.fuel_tank_2) },
      tank_3: { level: "", density: String(this.presets.fuel_tank_3) },
      tank_bottom: { level: "", density: String(this.presets.fuel_tank_bottom) },
      report_kg: "",
    };
    await this.recalculateFuel();
  }

  /** Resets oil sounding levels and barrels while preserving saved density presets. */
  async resetOilForm(): Promise<void> {
    this.oilForm = {
      left_vac: { level: "", density: String(this.presets.oil_left_vac) },
      right_vac: { level: "", density: String(this.presets.oil_right_vac) },
      barrels_kg: "",
      report_kg: "",
    };
    await this.recalculateOil();
  }

  /** Resets receiver inputs while preserving saved density preset. */
  async resetReceiverForm(): Promise<void> {
    this.receiverForm = {
      current_level_cm: "",
      incoming_kg: "",
      incoming_density: String(this.presets.receiver_density),
    };
    await this.recalculateReceiver();
  }

  private applyDraft(draft: WorkspaceDraft): void {
    const allowed: AppTab[] = ["fuel", "oil", "receiver", "history"];
    this.activeTab = allowed.includes(draft.active_tab) ? draft.active_tab : "fuel";
    this.fuelForm = {
      tank_1: { ...draft.fuel.tank_1 },
      tank_2: { ...draft.fuel.tank_2 },
      tank_3: { ...draft.fuel.tank_3 },
      tank_bottom: { ...draft.fuel.tank_bottom },
      report_kg: draft.fuel.report_kg,
    };
    this.oilForm = {
      left_vac: { ...draft.oil.left_vac },
      right_vac: { ...draft.oil.right_vac },
      barrels_kg: draft.oil.barrels_kg,
      report_kg: draft.oil.report_kg,
    };
    this.receiverForm = {
      current_level_cm: draft.receiver.current_level_cm,
      incoming_kg: draft.receiver.incoming_kg,
      incoming_density: draft.receiver.incoming_density,
    };
  }

  private scheduleDraftSave(): void {
    if (this.draftTimer) {
      clearTimeout(this.draftTimer);
    }
    this.draftTimer = setTimeout(() => {
      void this.persistDraftNow();
    }, 150);
  }

  private async persistDraftNow(): Promise<void> {
    const draft: WorkspaceDraft = {
      active_tab: this.activeTab,
      fuel: {
        tank_1: { ...this.fuelForm.tank_1 },
        tank_2: { ...this.fuelForm.tank_2 },
        tank_3: { ...this.fuelForm.tank_3 },
        tank_bottom: { ...this.fuelForm.tank_bottom },
        report_kg: this.fuelForm.report_kg,
      },
      oil: {
        left_vac: { ...this.oilForm.left_vac },
        right_vac: { ...this.oilForm.right_vac },
        barrels_kg: this.oilForm.barrels_kg,
        report_kg: this.oilForm.report_kg,
      },
      receiver: {
        current_level_cm: this.receiverForm.current_level_cm,
        incoming_kg: this.receiverForm.incoming_kg,
        incoming_density: this.receiverForm.incoming_density,
      },
      initialized: true,
    };
    try {
      await this.client.saveDraft(draft);
    } catch {
      return;
    }
  }

  private applyPresetsToForms(presets: DensityPresets): void {
    this.fuelForm.tank_1.density = String(presets.fuel_tank_1);
    this.fuelForm.tank_2.density = String(presets.fuel_tank_2);
    this.fuelForm.tank_3.density = String(presets.fuel_tank_3);
    this.fuelForm.tank_bottom.density = String(presets.fuel_tank_bottom);
    this.oilForm.left_vac.density = String(presets.oil_left_vac);
    this.oilForm.right_vac.density = String(presets.oil_right_vac);
    this.receiverForm.incoming_density = String(presets.receiver_density);
  }

  private async syncDensityPresets(): Promise<void> {
    const next: DensityPresets = {
      fuel_tank_1: parseNumericText(this.fuelForm.tank_1.density) ?? this.presets.fuel_tank_1,
      fuel_tank_2: parseNumericText(this.fuelForm.tank_2.density) ?? this.presets.fuel_tank_2,
      fuel_tank_3: parseNumericText(this.fuelForm.tank_3.density) ?? this.presets.fuel_tank_3,
      fuel_tank_bottom:
        parseNumericText(this.fuelForm.tank_bottom.density) ?? this.presets.fuel_tank_bottom,
      oil_left_vac: parseNumericText(this.oilForm.left_vac.density) ?? this.presets.oil_left_vac,
      oil_right_vac: parseNumericText(this.oilForm.right_vac.density) ?? this.presets.oil_right_vac,
      receiver_density:
        parseNumericText(this.receiverForm.incoming_density) ?? this.presets.receiver_density,
    };
    if (JSON.stringify(next) === JSON.stringify(this.presets)) {
      return;
    }
    this.presets = next;
    try {
      await this.client.savePresets(next);
    } catch {
      return;
    }
  }

  private parseFuelForm(): { input: FuelCalculationInput } | { errors: Record<string, string> } {
    const errors: Record<string, string> = {};
    const tank_1 = parseTank("tank_1", this.fuelForm.tank_1, errors);
    const tank_2 = parseTank("tank_2", this.fuelForm.tank_2, errors);
    const tank_3 = parseTank("tank_3", this.fuelForm.tank_3, errors);
    const tank_bottom = parseTank("tank_bottom", this.fuelForm.tank_bottom, errors);
    const report = parseOptionalNumericText(this.fuelForm.report_kg);
    if (report === "invalid") {
      errors["report_kg"] = "Введите число";
    }
    if (Object.keys(errors).length > 0 || report === "invalid") {
      return { errors };
    }
    return {
      input: {
        tank_1,
        tank_2,
        tank_3,
        tank_bottom,
        report_kg: report,
      },
    };
  }

  private parseOilForm(): { input: OilCalculationInput } | { errors: Record<string, string> } {
    const errors: Record<string, string> = {};
    const left_vac = parseTank("left_vac", this.oilForm.left_vac, errors);
    const right_vac = parseTank("right_vac", this.oilForm.right_vac, errors);
    const barrels_kg = parseNumericText(this.oilForm.barrels_kg);
    if (barrels_kg === null) {
      errors["barrels_kg"] = "Введите число";
    }
    const report = parseOptionalNumericText(this.oilForm.report_kg);
    if (report === "invalid") {
      errors["report_kg"] = "Введите число";
    }
    if (Object.keys(errors).length > 0 || barrels_kg === null || report === "invalid") {
      return { errors };
    }
    return {
      input: {
        left_vac,
        right_vac,
        barrels_kg,
        report_kg: report,
      },
    };
  }

  private parseReceiverForm():
    | { input: ReceiverCalculationInput }
    | { errors: Record<string, string> } {
    const errors: Record<string, string> = {};
    const current_level_cm = parseNumericText(this.receiverForm.current_level_cm);
    const incoming_kg = parseNumericText(this.receiverForm.incoming_kg);
    const incoming_density = parseNumericText(this.receiverForm.incoming_density);
    if (current_level_cm === null) {
      errors["current_level_cm"] = "Введите число";
    }
    if (incoming_kg === null) {
      errors["incoming_kg"] = "Введите число";
    }
    if (incoming_density === null) {
      errors["incoming_density"] = "Введите число";
    }
    if (
      Object.keys(errors).length > 0 ||
      current_level_cm === null ||
      incoming_kg === null ||
      incoming_density === null
    ) {
      return { errors };
    }
    return {
      input: {
        current_level_cm,
        incoming_kg,
        incoming_density,
      },
    };
  }

  private showToast(message: string): void {
    this.toastMessage = message;
    if (this.toastTimer) {
      clearTimeout(this.toastTimer);
    }
    this.toastTimer = setTimeout(() => {
      this.toastMessage = null;
    }, 2200);
  }
}

function parseTank(
  prefix: string,
  fields: TankFormFields,
  errors: Record<string, string>,
): { level_cm: number; density: number } {
  const level_cm = parseNumericText(fields.level);
  const density = parseNumericText(fields.density);
  if (level_cm === null) {
    errors[`${prefix}.level_cm`] = "Введите число";
  }
  if (density === null) {
    errors[`${prefix}.density`] = "Введите число";
  }
  return {
    level_cm: level_cm ?? 0,
    density: density ?? 0,
  };
}

function toTankStrings(tank: { level_cm: number; density: number }): TankFormFields {
  return {
    level: tank.level_cm === 0 ? "" : String(tank.level_cm),
    density: String(tank.density),
  };
}

function extractFieldErrors(error: unknown): Record<string, string> {
  if (typeof error === "object" && error !== null && "fields" in error) {
    const dto = error as CommandErrorDto;
    const mapped: Record<string, string> = {};
    for (const item of dto.fields) {
      mapped[item.field] = item.message;
    }
    return mapped;
  }
  return {};
}
