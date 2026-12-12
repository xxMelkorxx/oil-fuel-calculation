//! Local JSON file repository for calculation history and density presets.

use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

use crate::domain::models::{DensityPresets, DomainError, HistoryEntry, WorkspaceDraft};
use crate::domain::ports::{DraftRepository, HistoryRepository, PresetRepository};

const HISTORY_FILE: &str = "history.json";
const PRESETS_FILE: &str = "presets.json";
const DRAFT_FILE: &str = "draft.json";

/// Thread-safe JSON file storage rooted in the application data directory.
pub struct JsonFileStorage {
    base_dir: PathBuf,
    lock: Mutex<()>,
}

impl JsonFileStorage {
    /// Creates a new storage instance targeting the given directory.
    pub fn new(base_dir: PathBuf) -> Self {
        Self {
            base_dir,
            lock: Mutex::new(()),
        }
    }

    fn ensure_dir(&self) -> Result<(), DomainError> {
        fs::create_dir_all(&self.base_dir)
            .map_err(|e| DomainError::Storage(format!("Failed to create data dir: {e}")))
    }

    fn read_json<T: serde::de::DeserializeOwned + Default>(
        &self,
        filename: &str,
    ) -> Result<T, DomainError> {
        let path = self.base_dir.join(filename);
        if !path.exists() {
            return Ok(T::default());
        }
        let content = fs::read_to_string(&path)
            .map_err(|e| DomainError::Storage(format!("Failed to read {filename}: {e}")))?;
        serde_json::from_str(&content)
            .map_err(|e| DomainError::Storage(format!("Failed to parse {filename}: {e}")))
    }

    fn write_json<T: serde::Serialize>(
        &self,
        filename: &str,
        value: &T,
    ) -> Result<(), DomainError> {
        self.ensure_dir()?;
        let path = self.base_dir.join(filename);
        let serialized = serde_json::to_string_pretty(value)
            .map_err(|e| DomainError::Storage(format!("Failed to serialize {filename}: {e}")))?;
        fs::write(&path, serialized)
            .map_err(|e| DomainError::Storage(format!("Failed to write {filename}: {e}")))
    }
}

impl HistoryRepository for JsonFileStorage {
    fn list_entries(&self) -> Result<Vec<HistoryEntry>, DomainError> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| DomainError::Storage(e.to_string()))?;
        let mut entries: Vec<HistoryEntry> = self.read_json(HISTORY_FILE)?;
        entries.sort_by(|a, b| b.timestamp_ms.cmp(&a.timestamp_ms));
        Ok(entries)
    }

    fn save_entry(&self, entry: HistoryEntry) -> Result<HistoryEntry, DomainError> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| DomainError::Storage(e.to_string()))?;
        let mut entries: Vec<HistoryEntry> = self.read_json(HISTORY_FILE)?;
        entries.retain(|item| item.id != entry.id);
        entries.insert(0, entry.clone());
        self.write_json(HISTORY_FILE, &entries)?;
        Ok(entry)
    }

    fn delete_entry(&self, id: &str) -> Result<(), DomainError> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| DomainError::Storage(e.to_string()))?;
        let mut entries: Vec<HistoryEntry> = self.read_json(HISTORY_FILE)?;
        entries.retain(|item| item.id != id);
        self.write_json(HISTORY_FILE, &entries)
    }
}

impl PresetRepository for JsonFileStorage {
    fn load_presets(&self) -> Result<DensityPresets, DomainError> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| DomainError::Storage(e.to_string()))?;
        self.read_json(PRESETS_FILE)
    }

    fn save_presets(&self, presets: &DensityPresets) -> Result<(), DomainError> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| DomainError::Storage(e.to_string()))?;
        self.write_json(PRESETS_FILE, presets)
    }
}

impl DraftRepository for JsonFileStorage {
    fn load_draft(&self) -> Result<WorkspaceDraft, DomainError> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| DomainError::Storage(e.to_string()))?;
        self.read_json(DRAFT_FILE)
    }

    fn save_draft(&self, draft: &WorkspaceDraft) -> Result<(), DomainError> {
        let _guard = self
            .lock
            .lock()
            .map_err(|e| DomainError::Storage(e.to_string()))?;
        self.write_json(DRAFT_FILE, draft)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::models::{
        HistoryPayload, ReceiverCalculationInput, ReceiverCalculationResult,
    };

    #[test]
    fn persists_and_deletes_history_entries() {
        let dir = tempfile::tempdir().unwrap();
        let storage = JsonFileStorage::new(dir.path().to_path_buf());

        let entry = HistoryEntry {
            id: "entry-1".to_string(),
            timestamp_ms: 1_700_000_000_000,
            payload: HistoryPayload::Receiver {
                input: ReceiverCalculationInput {
                    current_level_cm: 134.0,
                    incoming_kg: 2000.0,
                    incoming_density: 0.833,
                },
                result: ReceiverCalculationResult {
                    current_volume_l: 12181.8,
                    incoming_volume_l: 2400.96,
                    total_volume_l: 14583.0,
                    result_level_cm: 150.5,
                },
            },
        };

        storage.save_entry(entry.clone()).unwrap();
        assert_eq!(storage.list_entries().unwrap(), vec![entry]);

        storage.delete_entry("entry-1").unwrap();
        assert!(storage.list_entries().unwrap().is_empty());
    }

    #[test]
    fn returns_default_presets_and_persists_updates() {
        let dir = tempfile::tempdir().unwrap();
        let storage = JsonFileStorage::new(dir.path().to_path_buf());

        assert_eq!(storage.load_presets().unwrap(), DensityPresets::default());

        let mut custom = DensityPresets::default();
        custom.fuel_tank_2 = 0.84;
        storage.save_presets(&custom).unwrap();
        assert_eq!(storage.load_presets().unwrap().fuel_tank_2, 0.84);
    }

    #[test]
    fn persists_and_restores_workspace_draft() {
        let dir = tempfile::tempdir().unwrap();
        let storage = JsonFileStorage::new(dir.path().to_path_buf());

        assert!(!storage.load_draft().unwrap().initialized);

        let mut draft = WorkspaceDraft::default();
        draft.active_tab = "oil".to_string();
        draft.oil.right_vac.level = "122".to_string();
        draft.initialized = true;
        storage.save_draft(&draft).unwrap();

        let loaded = storage.load_draft().unwrap();
        assert_eq!(loaded, draft);
    }
}
