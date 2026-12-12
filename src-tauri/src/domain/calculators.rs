//! Pure calculation functions reproducing Excel formulas for fuel, oil, and receiver sheets.

use crate::domain::models::{
    DomainError, FieldError, FuelCalculationInput, FuelCalculationResult, OilCalculationInput,
    OilCalculationResult, ReceiverCalculationInput, ReceiverCalculationResult,
    TankMeasurementResult,
};
use crate::domain::ports::CalibrationProvider;
use crate::domain::validation::{
    validate_fuel_input, validate_oil_input, validate_receiver_input,
};

const BOTTOM_TANK_LITERS_PER_CM: f64 = 11.8;

/// Computes fuel volumes, masses, rounded totals, and report discrepancy.
pub fn calculate_fuel(
    input: &FuelCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<FuelCalculationResult, DomainError> {
    validate_fuel_input(input, calibration)?;

    let tank_1 = build_tank_result(
        calibration.lookup_fuel_volume(input.tank_1.level_cm),
        input.tank_1.density,
    );
    let tank_2 = build_tank_result(
        calibration.lookup_fuel_volume(input.tank_2.level_cm),
        input.tank_2.density,
    );
    let tank_3 = build_tank_result(
        calibration.lookup_fuel_volume(input.tank_3.level_cm),
        input.tank_3.density,
    );
    let tank_bottom = build_tank_result(
        input.tank_bottom.level_cm * BOTTOM_TANK_LITERS_PER_CM,
        input.tank_bottom.density,
    );

    let total_volume_l =
        (tank_1.volume_l + tank_2.volume_l + tank_3.volume_l + tank_bottom.volume_l).round();
    let total_mass_kg =
        (tank_1.mass_kg + tank_2.mass_kg + tank_3.mass_kg + tank_bottom.mass_kg).round();
    let diff_kg = input.report_kg.map(|report| total_mass_kg - report);

    Ok(FuelCalculationResult {
        tank_1,
        tank_2,
        tank_3,
        tank_bottom,
        total_volume_l,
        total_mass_kg,
        diff_kg,
    })
}

/// Computes oil volumes, masses, rounded totals including barrels, and report discrepancy.
pub fn calculate_oil(
    input: &OilCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<OilCalculationResult, DomainError> {
    validate_oil_input(input, calibration)?;

    let left_vac = build_tank_result(
        calibration.lookup_oil_volume(input.left_vac.level_cm),
        input.left_vac.density,
    );
    let right_vac = build_tank_result(
        calibration.lookup_oil_volume(input.right_vac.level_cm),
        input.right_vac.density,
    );

    let total_volume_l = (left_vac.volume_l + right_vac.volume_l).round();
    let total_mass_kg = (left_vac.mass_kg + right_vac.mass_kg + input.barrels_kg).round();
    let diff_kg = input.report_kg.map(|report| total_mass_kg - report);

    Ok(OilCalculationResult {
        left_vac,
        right_vac,
        barrels_kg: input.barrels_kg,
        total_volume_l,
        total_mass_kg,
        diff_kg,
    })
}

/// Computes resulting tank volume and sounding level after receiving incoming fuel.
pub fn calculate_receiver(
    input: &ReceiverCalculationInput,
    calibration: &dyn CalibrationProvider,
) -> Result<ReceiverCalculationResult, DomainError> {
    validate_receiver_input(input, calibration)?;

    let current_volume_l = calibration.lookup_fuel_volume(input.current_level_cm);
    let incoming_volume_l = if input.incoming_kg == 0.0 {
        0.0
    } else {
        input.incoming_kg / input.incoming_density
    };
    let total_volume_l = (current_volume_l + incoming_volume_l).round();

    if total_volume_l > calibration.max_fuel_volume_l() {
        return Err(DomainError::Validation(vec![FieldError {
            field: "incoming_kg".to_string(),
            message: format!(
                "Превышен макс. объём танка ({} л)",
                calibration.max_fuel_volume_l()
            ),
        }]));
    }

    let result_level_cm = calibration.lookup_fuel_level(total_volume_l);

    Ok(ReceiverCalculationResult {
        current_volume_l,
        incoming_volume_l,
        total_volume_l,
        result_level_cm,
    })
}

fn build_tank_result(volume_l: f64, density: f64) -> TankMeasurementResult {
    TankMeasurementResult {
        volume_l,
        mass_kg: volume_l * density,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::TankMeasurementInput;

    struct MockCalibration;

    impl CalibrationProvider for MockCalibration {
        fn max_fuel_level_cm(&self) -> f64 {
            380.0
        }
        fn max_fuel_volume_l(&self) -> f64 {
            43490.0
        }
        fn max_oil_level_cm(&self) -> f64 {
            165.0
        }
        fn lookup_fuel_volume(&self, level_cm: f64) -> f64 {
            match level_cm {
                x if (x - 302.0).abs() < 1e-9 => 36575.4,
                x if (x - 273.5).abs() < 1e-9 => 32437.2,
                x if (x - 134.0).abs() < 1e-9 => 12181.8,
                _ => 0.0,
            }
        }
        fn lookup_fuel_level(&self, volume_l: f64) -> f64 {
            if (volume_l - 14583.0).abs() < 1e-9 {
                150.5
            } else {
                0.0
            }
        }
        fn lookup_oil_volume(&self, level_cm: f64) -> f64 {
            if (level_cm - 122.0).abs() < 1e-9 {
                3894.0
            } else {
                0.0
            }
        }
    }

    #[test]
    fn calculates_fuel_matching_excel_reference() {
        let input = FuelCalculationInput {
            tank_1: TankMeasurementInput {
                level_cm: 0.0,
                density: 0.0,
            },
            tank_2: TankMeasurementInput {
                level_cm: 302.0,
                density: 0.833,
            },
            tank_3: TankMeasurementInput {
                level_cm: 273.5,
                density: 0.834,
            },
            tank_bottom: TankMeasurementInput {
                level_cm: 114.0,
                density: 0.835,
            },
            report_kg: Some(58761.0),
        };
        let res = calculate_fuel(&input, &MockCalibration).unwrap();
        assert_eq!(res.total_volume_l, 70358.0);
        assert_eq!(res.total_mass_kg, 58643.0);
        assert_eq!(res.diff_kg, Some(-118.0));
    }

    #[test]
    fn calculates_oil_matching_excel_reference() {
        let input = OilCalculationInput {
            left_vac: TankMeasurementInput {
                level_cm: 0.0,
                density: 0.91,
            },
            right_vac: TankMeasurementInput {
                level_cm: 122.0,
                density: 0.91,
            },
            barrels_kg: 0.0,
            report_kg: Some(3336.0),
        };
        let res = calculate_oil(&input, &MockCalibration).unwrap();
        assert_eq!(res.total_volume_l, 3894.0);
        assert_eq!(res.total_mass_kg, 3544.0);
        assert_eq!(res.diff_kg, Some(208.0));
    }

    #[test]
    fn calculates_receiver_matching_excel_reference() {
        let input = ReceiverCalculationInput {
            current_level_cm: 134.0,
            incoming_kg: 2000.0,
            incoming_density: 0.833,
        };
        let res = calculate_receiver(&input, &MockCalibration).unwrap();
        assert_eq!(res.current_volume_l, 12181.8);
        assert!((res.incoming_volume_l - 2400.9603841536615).abs() < 1e-6);
        assert_eq!(res.total_volume_l, 14583.0);
        assert_eq!(res.result_level_cm, 150.5);
    }

    #[test]
    fn rejects_receiver_tank_overflow() {
        let input = ReceiverCalculationInput {
            current_level_cm: 302.0,
            incoming_kg: 10000.0,
            incoming_density: 0.8,
        };
        let err = calculate_receiver(&input, &MockCalibration).unwrap_err();
        match err {
            DomainError::Validation(list) => assert_eq!(list[0].field, "incoming_kg"),
            _ => panic!("expected overflow validation error"),
        }
    }
}
