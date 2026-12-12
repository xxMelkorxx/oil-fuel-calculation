//! Application service coordinating cached workspace draft persistence.

use std::sync::Arc;

use crate::domain::models::{DomainError, WorkspaceDraft};
use crate::domain::ports::DraftRepository;

/// Use-case facade for reading and saving the cached workspace draft.
pub struct DraftService {
    repository: Arc<dyn DraftRepository>,
}

impl DraftService {
    /// Creates a new draft service backed by the given repository.
    pub fn new(repository: Arc<dyn DraftRepository>) -> Self {
        Self { repository }
    }

    /// Loads the persisted workspace draft.
    pub fn load(&self) -> Result<WorkspaceDraft, DomainError> {
        self.repository.load_draft()
    }

    /// Saves the current workspace draft.
    pub fn save(&self, draft: &WorkspaceDraft) -> Result<(), DomainError> {
        self.repository.save_draft(draft)
    }
}
