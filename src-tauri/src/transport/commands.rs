//! Thin Tauri IPC command handlers delegating to application services.

use tauri::State;

use crate::application::calculation_service::CalculationService;
use crate::application::draft_service::DraftService;
use crate::application::history_service::HistoryService;
use crate::application::preset_service::PresetService;
use crate::domain::models::{
    DensityPresets, FuelCalculationInput, FuelCalculationResult, HistoryEntry, HistoryPayload,
    OilCalculationInput, OilCalculationResult, ReceiverCalculationInput, ReceiverCalculationResult,
    WorkspaceDraft,
};
use crate::transport::dto::CommandErrorDto;

/// Shared application container managed by Tauri state.
pub struct AppContainer {
    pub calculations: CalculationService,
    pub drafts: DraftService,
    pub history: HistoryService,
    pub presets: PresetService,
}

/// Computes fuel tank volumes, masses, totals, and report difference.
#[tauri::command]
pub fn compute_fuel(
    input: FuelCalculationInput,
    state: State<'_, AppContainer>,
) -> Result<FuelCalculationResult, CommandErrorDto> {
    state.calculations.compute_fuel(&input).map_err(Into::into)
}

/// Computes oil tank volumes, masses, totals, and report difference.
#[tauri::command]
pub fn compute_oil(
    input: OilCalculationInput,
    state: State<'_, AppContainer>,
) -> Result<OilCalculationResult, CommandErrorDto> {
    state.calculations.compute_oil(&input).map_err(Into::into)
}

/// Computes receiver intake volume and resulting sounding level.
#[tauri::command]
pub fn compute_receiver(
    input: ReceiverCalculationInput,
    state: State<'_, AppContainer>,
) -> Result<ReceiverCalculationResult, CommandErrorDto> {
    state
        .calculations
        .compute_receiver(&input)
        .map_err(Into::into)
}

/// Lists all persisted calculation history entries.
#[tauri::command]
pub fn list_history(state: State<'_, AppContainer>) -> Result<Vec<HistoryEntry>, CommandErrorDto> {
    state.history.list().map_err(Into::into)
}

/// Saves a calculation snapshot to local history.
#[tauri::command]
pub fn save_history(
    payload: HistoryPayload,
    state: State<'_, AppContainer>,
) -> Result<HistoryEntry, CommandErrorDto> {
    state.history.record(payload).map_err(Into::into)
}

/// Deletes a saved history entry by identifier.
#[tauri::command]
pub fn delete_history(id: String, state: State<'_, AppContainer>) -> Result<(), CommandErrorDto> {
    state.history.delete(&id).map_err(Into::into)
}

/// Loads persisted density presets.
#[tauri::command]
pub fn load_presets(state: State<'_, AppContainer>) -> Result<DensityPresets, CommandErrorDto> {
    state.presets.load().map_err(Into::into)
}

/// Persists updated density presets.
#[tauri::command]
pub fn save_presets(
    presets: DensityPresets,
    state: State<'_, AppContainer>,
) -> Result<(), CommandErrorDto> {
    state.presets.save(&presets).map_err(Into::into)
}

/// Loads cached workspace draft state.
#[tauri::command]
pub fn load_draft(state: State<'_, AppContainer>) -> Result<WorkspaceDraft, CommandErrorDto> {
    state.drafts.load().map_err(Into::into)
}

/// Persists cached workspace draft state.
#[tauri::command]
pub fn save_draft(
    draft: WorkspaceDraft,
    state: State<'_, AppContainer>,
) -> Result<(), CommandErrorDto> {
    state.drafts.save(&draft).map_err(Into::into)
}
