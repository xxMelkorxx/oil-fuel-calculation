//! Pure validation rules for calculation inputs.

use crate::domain::models::{
    DomainError, FieldError, FuelCalculationInput, OilCalculationInput, ReceiverCalculationInput,
    TankMeasurementInput,
};
use crate::domain::ports::CalibrationProvider;

/// Validates all numeric inputs for a fuel calculation.
pub fn validate_fuel_input(
    input: &FuelCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<(), DomainError> {
    let mut errors = Vec::new();
    let max_level = calibration.max_fuel_level_cm();

    validate_calibrated_tank(&input.tank_1, "tank_1", max_level, &mut errors);
    validate_calibrated_tank(&input.tank_2, "tank_2", max_level, &mut errors);
    validate_calibrated_tank(&input.tank_3, "tank_3", max_level, &mut errors);
    validate_non_negative(input.tank_bottom.level_cm, "tank_bottom.level_cm", &mut errors);
    validate_non_negative(input.tank_bottom.density, "tank_bottom.density", &mut errors);

    if let Some(report) = input.report_kg {
        validate_non_negative(report, "report_kg", &mut errors);
    }

    finalize(errors)
}

/// Validates all numeric inputs for an oil calculation.
pub fn validate_oil_input(
    input: &OilCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<(), DomainError> {
    let mut errors = Vec::new();
    let max_level = calibration.max_oil_level_cm();

    validate_calibrated_tank(&input.left_vac, "left_vac", max_level, &mut errors);
    validate_calibrated_tank(&input.right_vac, "right_vac", max_level, &mut errors);
    validate_non_negative(input.barrels_kg, "barrels_kg", &mut errors);

    if let Some(report) = input.report_kg {
        validate_non_negative(report, "report_kg", &mut errors);
    }

    finalize(errors)
}

/// Validates all numeric inputs for a receiver intake calculation.
pub fn validate_receiver_input(
    input: &ReceiverCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<(), DomainError> {
    let mut errors = Vec::new();
    let max_level = calibration.max_fuel_level_cm();

    validate_range(
        input.current_level_cm,
        0.0,
        max_level,
        "current_level_cm",
        &mut errors,
    );
    validate_non_negative(input.incoming_kg, "incoming_kg", &mut errors);
    validate_non_negative(input.incoming_density, "incoming_density", &mut errors);

    if input.incoming_kg > 0.0 && input.incoming_density <= 0.0 {
        errors.push(FieldError {
            field: "incoming_density".to_string(),
            message: "Уд. вес должен быть больше 0".to_string(),
        });
    }

    finalize(errors)
}

fn validate_calibrated_tank(
    tank: &TankMeasurementInput,
    prefix: &str,
    max_level: f64,
    errors: &mut Vec<FieldError>,
) {
    validate_range(
        tank.level_cm,
        0.0,
        max_level,
        &format!("{prefix}.level_cm"),
        errors,
    );
    validate_non_negative(tank.density, &format!("{prefix}.density"), errors);
}

fn validate_non_negative(value: f64, field: &str, errors: &mut Vec<FieldError>) {
    if !value.is_finite() || value < 0.0 {
        errors.push(FieldError {
            field: field.to_string(),
            message: "Значение не может быть отрицательным".to_string(),
        });
    }
}

fn validate_range(value: f64, min: f64, max: f64, field: &str, errors: &mut Vec<FieldError>) {
    if !value.is_finite() || value < min {
        errors.push(FieldError {
            field: field.to_string(),
            message: "Значение не может быть отрицательным".to_string(),
        });
    } else if value > max {
        errors.push(FieldError {
            field: field.to_string(),
            message: format!("Максимум по таблице: {max} см"),
        });
    }
}

fn finalize(errors: Vec<FieldError>) -> Result<(), DomainError> {
    if errors.is_empty() {
        Ok(())
    } else {
        Err(DomainError::Validation(errors))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct StubCalibration;

    impl CalibrationProvider for StubCalibration {
        fn max_fuel_level_cm(&self) -> f64 {
            380.0
        }
        fn max_fuel_volume_l(&self) -> f64 {
            43490.0
        }
        fn max_oil_level_cm(&self) -> f64 {
            165.0
        }
        fn lookup_fuel_volume(&self, _level_cm: f64) -> f64 {
            0.0
        }
        fn lookup_fuel_level(&self, _volume_l: f64) -> f64 {
            0.0
        }
        fn lookup_oil_volume(&self, _level_cm: f64) -> f64 {
            0.0
        }
    }

    #[test]
    fn rejects_fuel_level_above_table_max() {
        let input = FuelCalculationInput {
            tank_1: TankMeasurementInput {
                level_cm: 381.0,
                density: 0.833,
            },
            tank_2: TankMeasurementInput {
                level_cm: 0.0,
                density: 0.0,
            },
            tank_3: TankMeasurementInput {
                level_cm: 0.0,
                density: 0.0,
            },
            tank_bottom: TankMeasurementInput {
                level_cm: 0.0,
                density: 0.0,
            },
            report_kg: None,
        };
        let err = validate_fuel_input(&input, &StubCalibration).unwrap_err();
        match err {
            DomainError::Validation(list) => {
                assert_eq!(list.len(), 1);
                assert_eq!(list[0].field, "tank_1.level_cm");
            }
            _ => panic!("expected validation error"),
        }
    }

    #[test]
    fn rejects_zero_density_when_incoming_mass_positive() {
        let input = ReceiverCalculationInput {
            current_level_cm: 100.0,
            incoming_kg: 500.0,
            incoming_density: 0.0,
        };
        let err = validate_receiver_input(&input, &StubCalibration).unwrap_err();
        match err {
            DomainError::Validation(list) => {
                assert_eq!(list[0].field, "incoming_density");
            }
            _ => panic!("expected validation error"),
        }
    }

    #[test]
    fn allows_zero_density_when_incoming_mass_is_zero() {
        let input = ReceiverCalculationInput {
            current_level_cm: 100.0,
            incoming_kg: 0.0,
            incoming_density: 0.0,
        };
        assert!(validate_receiver_input(&input, &StubCalibration).is_ok());
    }
}
