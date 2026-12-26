//! Manual and automatic local backup creation, listing, pruning, and restore.

use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};
use souffleur_domain::workspace::DomainDocument;

use crate::atomic::{atomic_write_json, read_json_validated};
use crate::store::StorageStore;
use crate::StorageError;

static BACKUP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Origin of a local backup snapshot.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackupKind {
    Manual,
    Automatic,
}

/// Metadata describing one local backup file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackupManifest {
    pub id: String,
    pub kind: BackupKind,
    pub created_at_unix: u64,
    pub label: String,
    pub filename: String,
    pub byte_len: u64,
}

#[derive(Serialize, Deserialize)]
struct BackupEnvelope {
    manifest: BackupManifest,
    document: DomainDocument,
}

impl StorageStore {
    /// Creates an atomic local backup inside `portable_root/backups/`.
    pub fn create_backup(
        &self,
        doc: &DomainDocument,
        kind: BackupKind,
        label: &str,
        now_unix: u64,
    ) -> Result<BackupManifest, StorageError> {
        let seq = BACKUP_SEQ.fetch_add(1, Ordering::Relaxed);
        let kind_tag = match kind {
            BackupKind::Manual => "manual",
            BackupKind::Automatic => "auto",
        };
        let id = format!("{now_unix}-{kind_tag}-{seq}");
        let filename = format!("backup-{id}.json");
        let path = self.paths.backups_dir().join(&filename);

        let placeholder = BackupManifest {
            id: id.clone(),
            kind,
            created_at_unix: now_unix,
            label: label.trim().to_string(),
            filename: filename.clone(),
            byte_len: 0,
        };
        let env = BackupEnvelope {
            manifest: placeholder.clone(),
            document: doc.clone(),
        };
        atomic_write_json(&path, &env)?;
        let byte_len = fs::metadata(&path)?.len();
        let manifest = BackupManifest {
            byte_len,
            ..placeholder
        };
        Ok(manifest)
    }

    /// Lists all valid local backups sorted newest-first.
    pub fn list_backups(&self) -> Result<Vec<BackupManifest>, StorageError> {
        let dir = self.paths.backups_dir();
        if !dir.exists() {
            return Ok(Vec::new());
        }
        let mut manifests = Vec::new();
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(env) = read_json_validated::<BackupEnvelope>(&path) {
                let byte_len = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let mut m = env.manifest;
                m.byte_len = byte_len;
                manifests.push(m);
            }
        }
        manifests.sort_by(|a, b| {
            b.created_at_unix
                .cmp(&a.created_at_unix)
                .then_with(|| b.id.cmp(&a.id))
        });
        Ok(manifests)
    }

    /// Restores a local backup by filename (rejecting path traversal) and persists it as active.
    pub fn restore_backup(&self, filename: &str) -> Result<DomainDocument, StorageError> {
        if filename.is_empty()
            || filename.contains('/')
            || filename.contains('\\')
            || filename.contains("..")
        {
            return Err(StorageError::InvalidInput(format!(
                "invalid backup filename: {filename}"
            )));
        }
        let path = self.paths.backups_dir().join(filename);
        if !path.exists() {
            return Err(StorageError::NotFound(format!("backup {filename}")));
        }
        let env: BackupEnvelope = read_json_validated(&path)?;
        self.save_document(&env.document)?;
        Ok(env.document)
    }

    /// Removes older automatic backups, keeping at most `keep_latest` automatic snapshots.
    pub fn prune_automatic_backups(&self, keep_latest: usize) -> Result<usize, StorageError> {
        let manifests = self.list_backups()?;
        let mut auto_seen = 0usize;
        let mut removed = 0usize;
        for m in manifests {
            if m.kind == BackupKind::Automatic {
                auto_seen += 1;
                if auto_seen > keep_latest {
                    let path = self.paths.backups_dir().join(&m.filename);
                    if fs::remove_file(path).is_ok() {
                        removed += 1;
                    }
                }
            }
        }
        Ok(removed)
    }
}
