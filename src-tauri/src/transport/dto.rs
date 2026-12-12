//! Serializable transport DTOs and error payloads for Tauri IPC commands.

use serde::Serialize;

use crate::domain::models::{DomainError, FieldError};

/// Error structure serialized across the Tauri IPC boundary.
#[derive(Debug, Clone, Serialize)]
pub struct CommandErrorDto {
    pub kind: String,
    pub message: String,
    pub fields: Vec<FieldError>,
}

impl From<DomainError> for CommandErrorDto {
    fn from(error: DomainError) -> Self {
        match error {
            DomainError::Validation(fields) => Self {
                kind: "validation".to_string(),
                message: "Проверьте введённые значения".to_string(),
                fields,
            },
            DomainError::Storage(message) => Self {
                kind: "storage".to_string(),
                message,
                fields: Vec::new(),
            },
        }
    }
}
