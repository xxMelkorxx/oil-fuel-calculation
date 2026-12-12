//! Core domain data structures for fuel, oil, receiver calculations, presets, and history.

use serde::{Deserialize, Serialize};

/// Input measurement for a single calibrated tank.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TankMeasurementInput {
    pub level_cm: f64,
    pub density: f64,
}

/// Computed volume and mass for a single tank.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TankMeasurementResult {
    pub volume_l: f64,
    pub mass_kg: f64,
}

/// Input payload for fuel calculation across all four tanks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelCalculationInput {
    pub tank_1: TankMeasurementInput,
    pub tank_2: TankMeasurementInput,
    pub tank_3: TankMeasurementInput,
    pub tank_bottom: TankMeasurementInput,
    pub report_kg: Option<f64>,
}

/// Output result for fuel calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuelCalculationResult {
    pub tank_1: TankMeasurementResult,
    pub tank_2: TankMeasurementResult,
    pub tank_3: TankMeasurementResult,
    pub tank_bottom: TankMeasurementResult,
    pub total_volume_l: f64,
    pub total_mass_kg: f64,
    pub diff_kg: Option<f64>,
}

/// Input payload for oil calculation across vacuum tanks and barrels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OilCalculationInput {
    pub left_vac: TankMeasurementInput,
    pub right_vac: TankMeasurementInput,
    pub barrels_kg: f64,
    pub report_kg: Option<f64>,
}

/// Output result for oil calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OilCalculationResult {
    pub left_vac: TankMeasurementResult,
    pub right_vac: TankMeasurementResult,
    pub barrels_kg: f64,
    pub total_volume_l: f64,
    pub total_mass_kg: f64,
    pub diff_kg: Option<f64>,
}

/// Input payload for fuel receiver intake calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReceiverCalculationInput {
    pub current_level_cm: f64,
    pub incoming_kg: f64,
    pub incoming_density: f64,
}

/// Output result for fuel receiver intake calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ReceiverCalculationResult {
    pub current_volume_l: f64,
    pub incoming_volume_l: f64,
    pub total_volume_l: f64,
    pub result_level_cm: f64,
}

/// Persisted default densities for quick data entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DensityPresets {
    pub fuel_tank_1: f64,
    pub fuel_tank_2: f64,
    pub fuel_tank_3: f64,
    pub fuel_tank_bottom: f64,
    pub oil_left_vac: f64,
    pub oil_right_vac: f64,
    pub receiver_density: f64,
}

impl Default for DensityPresets {
    fn default() -> Self {
        Self {
            fuel_tank_1: 0.833,
            fuel_tank_2: 0.833,
            fuel_tank_3: 0.834,
            fuel_tank_bottom: 0.835,
            oil_left_vac: 0.91,
            oil_right_vac: 0.91,
            receiver_density: 0.833,
        }
    }
}

/// Tagged payload stored inside a calculation history entry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum HistoryPayload {
    Fuel {
        input: FuelCalculationInput,
        result: FuelCalculationResult,
    },
    Oil {
        input: OilCalculationInput,
        result: OilCalculationResult,
    },
    Receiver {
        input: ReceiverCalculationInput,
        result: ReceiverCalculationResult,
    },
}

/// Persisted snapshot of a completed calculation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: String,
    pub timestamp_ms: u64,
    pub payload: HistoryPayload,
}

/// Field-scoped validation failure descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FieldError {
    pub field: String,
    pub message: String,
}

/// Domain error variants returned by calculators and repositories.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "details", rename_all = "snake_case")]
pub enum DomainError {
    Validation(Vec<FieldError>),
    Storage(String),
}

/// Persisted editable text fields for a single tank row.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct TankDraft {
    pub level: String,
    pub density: String,
}

/// Persisted draft state for the fuel calculation screen.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct FuelDraft {
    pub tank_1: TankDraft,
    pub tank_2: TankDraft,
    pub tank_3: TankDraft,
    pub tank_bottom: TankDraft,
    pub report_kg: String,
}

/// Persisted draft state for the oil calculation screen.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OilDraft {
    pub left_vac: TankDraft,
    pub right_vac: TankDraft,
    pub barrels_kg: String,
    pub report_kg: String,
}

/// Persisted draft state for the receiver intake screen.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReceiverDraft {
    pub current_level_cm: String,
    pub incoming_kg: String,
    pub incoming_density: String,
}

/// Cached UI workspace state restored across application launches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkspaceDraft {
    pub active_tab: String,
    pub fuel: FuelDraft,
    pub oil: OilDraft,
    pub receiver: ReceiverDraft,
    pub initialized: bool,
}

impl Default for WorkspaceDraft {
    fn default() -> Self {
        Self {
            active_tab: "fuel".to_string(),
            fuel: FuelDraft::default(),
            oil: OilDraft::default(),
            receiver: ReceiverDraft::default(),
            initialized: false,
        }
    }
}
