//! Crash-safe atomic file persistence: write temp file -> flush + fsync -> atomic rename.

use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::StorageError;

static TMP_SEQ: AtomicU64 = AtomicU64::new(1);

/// Writes `bytes` to `target` atomically via a sibling temporary file, `sync_all`, and rename.
pub fn atomic_write_bytes(target: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    let parent = target.parent().ok_or_else(|| {
        StorageError::InvalidInput(format!("target path has no parent: {}", target.display()))
    })?;
    fs::create_dir_all(parent)?;

    let file_name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("data");
    let seq = TMP_SEQ.fetch_add(1, Ordering::Relaxed);
    let pid = std::process::id();
    let tmp_path: PathBuf = parent.join(format!(".{file_name}.{pid}.{seq}.tmp"));

    let write_result = (|| -> Result<(), StorageError> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_result {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }

    if let Err(err) = fs::rename(&tmp_path, target) {
        let _ = fs::remove_file(&tmp_path);
        return Err(StorageError::Io(err));
    }

    Ok(())
}

/// Serializes `value` as pretty JSON and writes it atomically to `target`.
pub fn atomic_write_json<T: Serialize>(target: &Path, value: &T) -> Result<(), StorageError> {
    let bytes = serde_json::to_vec_pretty(value)?;
    atomic_write_bytes(target, &bytes)
}

/// Reads and deserializes a JSON file without panicking on malformed or missing files.
pub fn read_json_validated<T: DeserializeOwned>(path: &Path) -> Result<T, StorageError> {
    let bytes = fs::read(path)?;
    let parsed = serde_json::from_slice(&bytes)?;
    Ok(parsed)
}
