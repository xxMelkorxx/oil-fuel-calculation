//! Application library entrypoint assembling layers and Tauri runtime.

pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod transport;

use std::sync::Arc;
use tauri::Manager;

use crate::application::calculation_service::CalculationService;
use crate::application::draft_service::DraftService;
use crate::application::history_service::HistoryService;
use crate::application::preset_service::PresetService;
use crate::infrastructure::embedded_calibration::EmbeddedCalibrationProvider;
use crate::infrastructure::json_storage::JsonFileStorage;
use crate::transport::commands::{
    compute_fuel, compute_oil, compute_receiver, delete_history, list_history, load_draft,
    load_presets, save_draft, save_history, save_presets, AppContainer,
};

/// Initializes dependencies and runs the Tauri application lifecycle.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let calibration = Arc::new(EmbeddedCalibrationProvider);
            let storage = Arc::new(JsonFileStorage::new(data_dir));

            let container = AppContainer {
                calculations: CalculationService::new(calibration),
                drafts: DraftService::new(storage.clone()),
                history: HistoryService::new(storage.clone()),
                presets: PresetService::new(storage),
            };
            app.manage(container);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            compute_fuel,
            compute_oil,
            compute_receiver,
            list_history,
            save_history,
            delete_history,
            load_presets,
            save_presets,
            load_draft,
            save_draft,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
