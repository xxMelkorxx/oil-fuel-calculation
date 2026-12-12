//! Application service coordinating calculation history persistence.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::models::{DomainError, HistoryEntry, HistoryPayload};
use crate::domain::ports::HistoryRepository;

/// Use-case facade managing saved calculation snapshots.
pub struct HistoryService {
    repository: Arc<dyn HistoryRepository>,
}

impl HistoryService {
    /// Creates a new history service backed by the given repository.
    pub fn new(repository: Arc<dyn HistoryRepository>) -> Self {
        Self { repository }
    }

    /// Returns all saved history entries ordered newest first.
    pub fn list(&self) -> Result<Vec<HistoryEntry>, DomainError> {
        self.repository.list_entries()
    }

    /// Records a new calculation snapshot with a generated identifier and timestamp.
    pub fn record(&self, payload: HistoryPayload) -> Result<HistoryEntry, DomainError> {
        let timestamp_ms = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        let entry = HistoryEntry {
            id: format!("calc-{timestamp_ms}"),
            timestamp_ms,
            payload,
        };
        self.repository.save_entry(entry)
    }

    /// Deletes a saved history entry by identifier.
    pub fn delete(&self, id: &str) -> Result<(), DomainError> {
        self.repository.delete_entry(id)
    }
}
