//! Separation between portable user data and machine-local state.

use std::fs;
use std::path::PathBuf;

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{LayoutId, OutputId, ProjectId, ShowId};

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

/// Persisted operator UI session state for instant restart / hot reload.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UiSessionState {
    pub active_tab: String,
    pub drawer_open: bool,
    pub drawer_tab: String,
    pub active_show_id: Option<ShowId>,
    pub active_layout_id: Option<LayoutId>,
    pub live_slide_index: usize,
    pub output_locked: bool,
    pub audience_window_open: bool,
    pub broadcast_window_open: bool,
    pub stage_window_open: bool,
}

impl Default for UiSessionState {
    fn default() -> Self {
        Self {
            active_tab: "show".to_string(),
            drawer_open: true,
            drawer_tab: "shows".to_string(),
            active_show_id: None,
            active_layout_id: None,
            live_slide_index: 0,
            output_locked: false,
            audience_window_open: false,
            broadcast_window_open: false,
            stage_window_open: false,
        }
    }
}

/// Persisted customizable operator keyboard shortcuts (machine-local).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeyBindingsConfig {
    pub next_slide: String,
    pub next_slide_alt: String,
    pub previous_slide: String,
    pub clear_all: String,
    pub clear_background: String,
    pub clear_slide: String,
    pub clear_overlays: String,
    pub clear_audio: String,
    pub section_jump_keys: BTreeMap<String, String>,
}

impl Default for KeyBindingsConfig {
    fn default() -> Self {
        let mut section_jump_keys = BTreeMap::new();
        for (name, key) in [
            ("Verse", "V"),
            ("Chorus", "C"),
            ("Bridge", "B"),
            ("Pre-Chorus", "P"),
            ("Intro", "I"),
            ("Outro", "O"),
            ("Tag", "T"),
        ] {
            section_jump_keys.insert(name.to_string(), key.to_string());
        }
        Self {
            next_slide: "ArrowRight".to_string(),
            next_slide_alt: "Space".to_string(),
            previous_slide: "ArrowLeft".to_string(),
            clear_all: "Escape".to_string(),
            clear_background: "F1".to_string(),
            clear_slide: "F2".to_string(),
            clear_overlays: "F3".to_string(),
            clear_audio: "F4".to_string(),
            section_jump_keys,
        }
    }
}

/// Persisted multi-monitor output routing (monitor display name per output role).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutputMonitorRouting {
    pub audience_monitor: Option<String>,
    pub broadcast_monitor: Option<String>,
    pub stage_monitor: Option<String>,
}

/// Machine-local state strictly excluded from portable user data.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineLocalState {
    pub window_bounds: Option<WindowBounds>,
    pub display_assignments: Vec<DisplayAssignment>,
    pub last_project_id: Option<ProjectId>,
    pub ui_theme: String,
    #[serde(default)]
    pub session: Option<UiSessionState>,
    #[serde(default)]
    pub keybindings: KeyBindingsConfig,
    #[serde(default)]
    pub output_routing: OutputMonitorRouting,
}

impl Default for MachineLocalState {
    fn default() -> Self {
        Self {
            window_bounds: None,
            display_assignments: Vec::new(),
            last_project_id: None,
            ui_theme: "dark".to_string(),
            session: None,
            keybindings: KeyBindingsConfig::default(),
            output_routing: OutputMonitorRouting::default(),
        }
    }
}
