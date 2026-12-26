//! Hierarchical folders, ordered project playlists, and session played-state tracking.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{FolderId, ItemId, LayoutId, OverlayId, ProjectId, ShowId};

use crate::color::ColorRgba;

/// Hierarchical folder organizing projects.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub id: FolderId,
    pub name: String,
    pub parent_id: Option<FolderId>,
}

/// Item types permitted in an ordered [`Project`] playlist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum ProjectItemKind {
    Show {
        show_id: ShowId,
        layout_override: Option<LayoutId>,
    },
    Media {
        path: String,
        name: String,
        is_video: bool,
    },
    Audio {
        path: String,
        name: String,
    },
    Overlay {
        overlay_id: OverlayId,
    },
    Pdf {
        path: String,
        name: String,
    },
    Section {
        label: String,
        color: ColorRgba,
    },
}

/// Single entry in an ordered [`Project`] playlist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectItem {
    pub id: ItemId,
    pub kind: ProjectItemKind,
}

/// Ordered service playlist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    pub id: ProjectId,
    pub name: String,
    pub folder_id: Option<FolderId>,
    pub items: Vec<ProjectItem>,
}

/// Tracks which project items have been presented during the current live session.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionPlayedState {
    played_items: BTreeSet<ItemId>,
}

impl SessionPlayedState {
    /// Marks `item_id` as presented in the current session.
    pub fn mark_played(&mut self, item_id: ItemId) {
        self.played_items.insert(item_id);
    }

    /// Returns `true` if `item_id` has been presented in the current session.
    pub fn is_played(&self, item_id: ItemId) -> bool {
        self.played_items.contains(&item_id)
    }

    /// Returns all played item IDs in deterministic sorted order.
    pub fn all_played(&self) -> Vec<ItemId> {
        self.played_items.iter().copied().collect()
    }

    /// Resets session played state.
    pub fn clear(&mut self) {
        self.played_items.clear();
    }
}
