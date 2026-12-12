//! Abstract ports defining domain boundaries for calibration lookup and persistence.

use crate::domain::models::{DensityPresets, DomainError, HistoryEntry, WorkspaceDraft};

/// Abstraction over fuel and oil calibration lookup tables.
pub trait CalibrationProvider: Send + Sync {
    /// Returns the maximum supported fuel sounding level in centimeters.
    fn max_fuel_level_cm(&self) -> f64;

    /// Returns the maximum supported fuel tank volume in liters.
    fn max_fuel_volume_l(&self) -> f64;

    /// Returns the maximum supported oil sounding level in centimeters.
    fn max_oil_level_cm(&self) -> f64;

    /// Resolves fuel tank volume in liters using floor lookup matching Excel VLOOKUP.
    fn lookup_fuel_volume(&self, level_cm: f64) -> f64;

    /// Resolves fuel tank sounding level in centimeters by volume using floor lookup.
    fn lookup_fuel_level(&self, volume_l: f64) -> f64;

    /// Resolves oil tank volume in liters using piecewise linear interpolation.
    fn lookup_oil_volume(&self, level_cm: f64) -> f64;
}

/// Abstraction over local calculation history persistence.
pub trait HistoryRepository: Send + Sync {
    /// Returns all persisted history entries ordered newest first.
    fn list_entries(&self) -> Result<Vec<HistoryEntry>, DomainError>;

    /// Appends or updates a history entry in persistent storage.
    fn save_entry(&self, entry: HistoryEntry) -> Result<HistoryEntry, DomainError>;

    /// Removes a history entry by identifier.
    fn delete_entry(&self, id: &str) -> Result<(), DomainError>;
}

/// Abstraction over local density preset persistence.
pub trait PresetRepository: Send + Sync {
    /// Loads saved density presets or returns defaults if none exist.
    fn load_presets(&self) -> Result<DensityPresets, DomainError>;

    /// Persists density presets.
    fn save_presets(&self, presets: &DensityPresets) -> Result<(), DomainError>;
}

/// Abstraction over local cached workspace draft persistence.
pub trait DraftRepository: Send + Sync {
    /// Loads cached workspace draft or returns defaults if none exist.
    fn load_draft(&self) -> Result<WorkspaceDraft, DomainError>;

    /// Persists the current workspace draft.
    fn save_draft(&self, draft: &WorkspaceDraft) -> Result<(), DomainError>;
}
