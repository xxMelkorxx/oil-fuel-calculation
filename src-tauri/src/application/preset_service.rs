//! Application service coordinating default density presets.

use std::sync::Arc;

use crate::domain::models::{DensityPresets, DomainError};
use crate::domain::ports::PresetRepository;

/// Use-case facade for reading and saving density presets.
pub struct PresetService {
    repository: Arc<dyn PresetRepository>,
}

impl PresetService {
    /// Creates a new preset service backed by the given repository.
    pub fn new(repository: Arc<dyn PresetRepository>) -> Self {
        Self { repository }
    }

    /// Loads persisted density presets.
    pub fn load(&self) -> Result<DensityPresets, DomainError> {
        self.repository.load_presets()
    }

    /// Saves updated density presets.
    pub fn save(&self, presets: &DensityPresets) -> Result<(), DomainError> {
        self.repository.save_presets(presets)
    }
}
