//! Separation between portable user data and machine-local state.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{OutputId, ProjectId};

use crate::StorageError;

/// Directory roots separating portable user content from machine-local state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoragePaths {
    pub portable_root: PathBuf,
    pub local_root: PathBuf,
}

impl StoragePaths {
    /// Creates a [`StoragePaths`] pair.
    pub fn new(portable_root: impl Into<PathBuf>, local_root: impl Into<PathBuf>) -> Self {
        Self {
            portable_root: portable_root.into(),
            local_root: local_root.into(),
        }
    }

    /// Returns the default OS-separated portable and machine-local storage roots.
    pub fn default_app_paths() -> Self {
        let portable_root = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("souffleur").join("portable"))
            .unwrap_or_else(|| PathBuf::from("souffleur_data").join("portable"));
        let local_root = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("souffleur").join("local"))
            .unwrap_or_else(|| PathBuf::from("souffleur_data").join("local"));
        Self::new(portable_root, local_root)
    }

    /// Ensures all portable and machine-local subdirectories exist.
    pub fn ensure_directories(&self) -> Result<(), StorageError> {
        for sub in [
            "shows",
            "projects",
            "bibles",
            "templates",
            "overlays",
            "stage_layouts",
            "output_styles",
            "backups",
        ] {
            fs::create_dir_all(self.portable_root.join(sub))?;
        }
        for sub in ["thumbnails", "cache", "logs"] {
            fs::create_dir_all(self.local_root.join(sub))?;
        }
        Ok(())
    }

    pub fn document_path(&self) -> PathBuf {
        self.portable_root.join("document.json")
    }

    pub fn autosave_path(&self) -> PathBuf {
        self.portable_root.join("document.autosave.json")
    }

    pub fn shadow_backup_path(&self) -> PathBuf {
        self.portable_root.join("document.bak.json")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.portable_root.join("backups")
    }

    pub fn machine_local_state_path(&self) -> PathBuf {
        self.local_root.join("machine_local.json")
    }
}

/// Persisted operator window geometry (machine-local only).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// Persisted physical monitor assignment for a live output (machine-local only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayAssignment {
    pub output_id: OutputId,
    pub monitor_name: String,
    pub bounds: WindowBounds,
}

/// Machine-local state strictly excluded from portable user data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineLocalState {
    pub window_bounds: Option<WindowBounds>,
    pub display_assignments: Vec<DisplayAssignment>,
    pub last_project_id: Option<ProjectId>,
    pub ui_theme: String,
}

impl Default for MachineLocalState {
    fn default() -> Self {
        Self {
            window_bounds: None,
            display_assignments: Vec::new(),
            last_project_id: None,
            ui_theme: "dark".to_string(),
        }
    }
}
