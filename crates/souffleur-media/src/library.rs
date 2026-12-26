//! Local media and audio folder scanning.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::MediaError;

/// Classification of a discovered local media file.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MediaKind {
    Image,
    Video,
    Audio,
}

/// Discovered local media or audio entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MediaEntry {
    pub path: PathBuf,
    pub name: String,
    pub kind: MediaKind,
    pub extension: String,
    pub byte_len: u64,
}

/// Classifies a file extension into [`MediaKind`], if supported.
pub fn classify_extension(ext: &str) -> Option<MediaKind> {
    match ext.to_ascii_lowercase().as_str() {
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" => Some(MediaKind::Image),
        "mp4" | "mov" | "mkv" | "webm" | "avi" => Some(MediaKind::Video),
        "mp3" | "wav" | "ogg" | "flac" | "m4a" | "aac" => Some(MediaKind::Audio),
        _ => None,
    }
}

/// Scans `dir` for supported image and video files without recursing into hidden directories.
pub fn scan_media_folder(dir: &Path) -> Result<Vec<MediaEntry>, MediaError> {
    scan_folder_filtered(dir, |k| matches!(k, MediaKind::Image | MediaKind::Video))
}

/// Scans `dir` for supported audio files.
pub fn scan_audio_folder(dir: &Path) -> Result<Vec<MediaEntry>, MediaError> {
    scan_folder_filtered(dir, |k| matches!(k, MediaKind::Audio))
}

fn scan_folder_filtered(
    dir: &Path,
    predicate: impl Fn(MediaKind) -> bool,
) -> Result<Vec<MediaEntry>, MediaError> {
    if !dir.exists() || !dir.is_dir() {
        return Err(MediaError::InvalidFolder(format!(
            "not an existing directory: {}",
            dir.display()
        )));
    }
    let mut entries = Vec::new();
    for item in fs::read_dir(dir)? {
        let item = item?;
        let path = item.path();
        if !path.is_file() {
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        let extension = ext.to_ascii_lowercase();
        let Some(kind) = classify_extension(&extension) else {
            continue;
        };
        if !predicate(kind) {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("media")
            .to_string();
        let byte_len = item.metadata().map(|m| m.len()).unwrap_or(0);
        entries.push(MediaEntry {
            path,
            name,
            kind,
            extension,
            byte_len,
        });
    }
    entries.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}
