//! Application service coordinating domain calculations via calibration abstractions.

use std::sync::Arc;

use crate::domain::calculators::{calculate_fuel, calculate_oil, calculate_receiver};
use crate::domain::models::{
    DomainError, FuelCalculationInput, FuelCalculationResult, OilCalculationInput,
    OilCalculationResult, ReceiverCalculationInput, ReceiverCalculationResult,
};
use crate::domain::ports::CalibrationProvider;

/// Use-case facade executing validated fuel, oil, and receiver calculations.
pub struct CalculationService {
    calibration: Arc<dyn CalibrationProvider>,
}

impl CalculationService {
    /// Creates a new calculation service backed by the given calibration provider.
    pub fn new(calibration: Arc<dyn CalibrationProvider>) -> Self {
        Self { calibration }
    }

    /// Executes the fuel calculation scenario.
    pub fn compute_fuel(
        &self,
        input: &FuelCalculationInput,
    ) -> Result<FuelCalculationResult, DomainError> {
        calculate_fuel(input, self.calibration.as_ref())
    }

    /// Executes the oil calculation scenario.
    pub fn compute_oil(
        &self,
        input: &OilCalculationInput,
    ) -> Result<OilCalculationResult, DomainError> {
        calculate_oil(input, self.calibration.as_ref())
    }

    /// Executes the receiver intake calculation scenario.
    pub fn compute_receiver(
        &self,
        input: &ReceiverCalculationInput,
    ) -> Result<ReceiverCalculationResult, DomainError> {
        calculate_receiver(input, self.calibration.as_ref())
    }
}
