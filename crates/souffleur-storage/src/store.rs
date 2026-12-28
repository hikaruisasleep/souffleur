//! Crash-safe document persistence, autosave, and multi-tier corruption recovery.

use std::fs;

use serde::{Deserialize, Serialize};
use souffleur_domain::workspace::DomainDocument;

use crate::atomic::{atomic_write_bytes, atomic_write_json, read_json_validated};
use crate::layout::{MachineLocalState, StoragePaths};
use crate::StorageError;

/// Indicates which source supplied the loaded [`DomainDocument`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "source", content = "detail", rename_all = "snake_case")]
pub enum RecoverySource {
    Primary,
    Autosave,
    ShadowBackup,
    LocalBackup(String),
    FreshEmpty,
}

/// Diagnostic report produced by [`StorageStore::load_document_with_recovery`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryReport {
    pub source: RecoverySource,
    pub warnings: Vec<String>,
}

/// Manages portable and machine-local persistence for a souffleur workspace.
#[derive(Clone, Debug)]
pub struct StorageStore {
    pub paths: StoragePaths,
}

impl StorageStore {
    /// Initializes directory layout and returns a [`StorageStore`].
    pub fn new(paths: StoragePaths) -> Result<Self, StorageError> {
        paths.ensure_directories()?;
        Ok(Self { paths })
    }

    /// Saves `doc` atomically to `document.json`, updating `document.bak.json` first when valid.
    pub fn save_document(&self, doc: &DomainDocument) -> Result<(), StorageError> {
        let primary = self.paths.document_path();
        if primary.exists() && read_json_validated::<DomainDocument>(&primary).is_ok() {
            if let Ok(existing_bytes) = fs::read(&primary) {
                let _ = atomic_write_bytes(&self.paths.shadow_backup_path(), &existing_bytes);
            }
        }
        atomic_write_json(&primary, doc)
    }

    /// Writes `doc` atomically to `document.autosave.json`.
    pub fn autosave_document(&self, doc: &DomainDocument) -> Result<(), StorageError> {
        atomic_write_json(&self.paths.autosave_path(), doc)
    }

    /// Loads the [`DomainDocument`] using a crash-recovery fallback chain:
    /// Primary -> Autosave -> ShadowBackup -> newest valid LocalBackup -> FreshEmpty.
    pub fn load_document_with_recovery(
        &self,
    ) -> Result<(DomainDocument, RecoveryReport), StorageError> {
        let mut warnings = Vec::new();

        let candidates = [
            (
                self.paths.document_path(),
                RecoverySource::Primary,
                "primary document",
            ),
            (
                self.paths.autosave_path(),
                RecoverySource::Autosave,
                "autosave document",
            ),
            (
                self.paths.shadow_backup_path(),
                RecoverySource::ShadowBackup,
                "shadow backup",
            ),
        ];

        for (path, source, label) in candidates {
            if !path.exists() {
                continue;
            }
            match read_json_validated::<DomainDocument>(&path) {
                Ok(doc) => {
                    return Ok((doc, RecoveryReport { source, warnings }));
                }
                Err(err) => {
                    warnings.push(format!(
                        "failed to load {label} ({}): {err}",
                        path.display()
                    ));
                }
            }
        }

        if let Ok(backups) = self.list_backups() {
            for manifest in backups {
                let backup_path = self.paths.backups_dir().join(&manifest.filename);
                match read_json_validated::<DomainDocument>(&backup_path) {
                    Ok(doc) => {
                        return Ok((
                            doc,
                            RecoveryReport {
                                source: RecoverySource::LocalBackup(manifest.filename),
                                warnings,
                            },
                        ));
                    }
                    Err(err) => {
                        warnings.push(format!(
                            "failed to load backup {}: {err}",
                            manifest.filename
                        ));
                    }
                }
            }
        }

        Ok((
            DomainDocument::new(),
            RecoveryReport {
                source: RecoverySource::FreshEmpty,
                warnings,
            },
        ))
    }

    /// Saves machine-local state under `local_root`.
    pub fn save_machine_local(&self, state: &MachineLocalState) -> Result<(), StorageError> {
        atomic_write_json(&self.paths.machine_local_state_path(), state)
    }

    /// Loads machine-local state, returning defaults if missing or corrupted.
    pub fn load_machine_local(&self) -> Result<MachineLocalState, StorageError> {
        let path = self.paths.machine_local_state_path();
        if !path.exists() {
            return Ok(MachineLocalState::default());
        }
        match read_json_validated::<MachineLocalState>(&path) {
            Ok(state) => Ok(state),
            Err(_) => Ok(MachineLocalState::default()),
        }
    }
}
