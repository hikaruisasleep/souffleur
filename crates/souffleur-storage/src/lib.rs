//! Portable vs. machine-local storage separation, crash-safe atomic persistence,
//! local backups, plain-text/PDF importers, and portable bundle/PDF exporters.

use thiserror::Error;

pub mod atomic;
pub mod backup;
pub mod export;
pub mod import_pdf;
pub mod import_text;
pub mod layout;
pub mod store;

/// Errors returned by storage, recovery, import, and export operations.
#[derive(Debug, Error)]
pub enum StorageError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid or untrusted input: {0}")]
    InvalidInput(String),
    #[error("not found: {0}")]
    NotFound(String),
}
