//! Calibration provider backed by compile-time embedded tables extracted from Excel.

use crate::domain::ports::CalibrationProvider;
use crate::infrastructure::calibration_data::{
    FUEL_LEVEL_TO_VOLUME, FUEL_VOLUME_TO_LEVEL, OIL_LEVEL_TO_VOLUME,
};

/// Static calibration provider using embedded vessel calibration tables.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmbeddedCalibrationProvider;

impl CalibrationProvider for EmbeddedCalibrationProvider {
    fn max_fuel_level_cm(&self) -> f64 {
        FUEL_LEVEL_TO_VOLUME.last().map(|p| p.0).unwrap_or(0.0)
    }

    fn max_fuel_volume_l(&self) -> f64 {
        FUEL_LEVEL_TO_VOLUME.last().map(|p| p.1).unwrap_or(0.0)
    }

    fn max_oil_level_cm(&self) -> f64 {
        OIL_LEVEL_TO_VOLUME.last().map(|p| p.0).unwrap_or(0.0)
    }

    fn lookup_fuel_volume(&self, level_cm: f64) -> f64 {
        lookup_floor(FUEL_LEVEL_TO_VOLUME, level_cm)
    }

    fn lookup_fuel_level(&self, volume_l: f64) -> f64 {
        if volume_l < FUEL_VOLUME_TO_LEVEL[1].0 {
            return 0.0;
        }
        lookup_floor(&FUEL_VOLUME_TO_LEVEL[1..], volume_l)
    }

    fn lookup_oil_volume(&self, level_cm: f64) -> f64 {
        let base = lookup_floor(OIL_LEVEL_TO_VOLUME, level_cm);
        let frac = level_cm.rem_euclid(1.0);
        if frac == 0.0 {
            return base;
        }
        let next = lookup_floor(OIL_LEVEL_TO_VOLUME, level_cm + 1.0);
        base + (next - base) * frac
    }
}

fn lookup_floor(table: &[(f64, f64)], key: f64) -> f64 {
    let idx = table.partition_point(|&(k, _)| k <= key);
    if idx == 0 {
        0.0
    } else {
        table[idx - 1].1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::calculators::{calculate_fuel, calculate_oil, calculate_receiver};
    use crate::domain::models::{
        FuelCalculationInput, OilCalculationInput, ReceiverCalculationInput, TankMeasurementInput,
    };

    #[test]
    fn matches_excel_fuel_sheet_end_to_end() {
        let provider = EmbeddedCalibrationProvider;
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
        let res = calculate_fuel(&input, &provider).unwrap();
        assert_eq!(res.tank_2.volume_l, 36575.4);
        assert_eq!(res.tank_3.volume_l, 32437.2);
        assert_eq!(res.tank_bottom.volume_l, 1345.2);
        assert_eq!(res.total_volume_l, 70358.0);
        assert_eq!(res.total_mass_kg, 58643.0);
        assert_eq!(res.diff_kg, Some(-118.0));
    }

    #[test]
    fn matches_excel_oil_sheet_end_to_end() {
        let provider = EmbeddedCalibrationProvider;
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
        let res = calculate_oil(&input, &provider).unwrap();
        assert_eq!(res.right_vac.volume_l, 3894.0);
        assert_eq!(res.total_volume_l, 3894.0);
        assert_eq!(res.total_mass_kg, 3544.0);
        assert_eq!(res.diff_kg, Some(208.0));
    }

    #[test]
    fn interpolates_fractional_oil_level_like_excel() {
        let provider = EmbeddedCalibrationProvider;
        let vol = provider.lookup_oil_volume(5.5);
        assert!((vol - 47.6).abs() < 1e-9);
    }

    #[test]
    fn uses_floor_vlookup_for_fractional_fuel_level() {
        let provider = EmbeddedCalibrationProvider;
        assert_eq!(
            provider.lookup_fuel_volume(273.3),
            provider.lookup_fuel_volume(273.0)
        );
        assert_eq!(provider.lookup_fuel_volume(4.9), 0.0);
    }

    #[test]
    fn matches_excel_receiver_sheet_end_to_end() {
        let provider = EmbeddedCalibrationProvider;
        let input = ReceiverCalculationInput {
            current_level_cm: 134.0,
            incoming_kg: 2000.0,
            incoming_density: 0.833,
        };
        let res = calculate_receiver(&input, &provider).unwrap();
        assert_eq!(res.current_volume_l, 12181.8);
        assert_eq!(res.total_volume_l, 14583.0);
        assert_eq!(res.result_level_cm, 150.5);
    }
}
