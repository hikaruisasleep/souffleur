//! Reusable overlay canvases and lock-aware active overlay tracking.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use souffleur_core::ids::OverlayId;

use crate::item::SlideItem;

/// Reusable overlay canvas that can be locked so it survives "Clear Overlays".
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Overlay {
    pub id: OverlayId,
    pub name: String,
    pub locked: bool,
    pub items: Vec<SlideItem>,
}

/// Active overlay stack for the live compositor's Overlays layer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActiveOverlays {
    active: Vec<OverlayId>,
}

impl ActiveOverlays {
    /// Activates `id` if not already active.
    pub fn activate(&mut self, id: OverlayId) {
        if !self.active.contains(&id) {
            self.active.push(id);
        }
    }

    /// Deactivates `id` if active.
    pub fn deactivate(&mut self, id: OverlayId) {
        self.active.retain(|existing| *existing != id);
    }

    /// Clears all unlocked overlays while keeping overlays marked `locked = true`.
    pub fn clear_unlocked(&mut self, overlays: &BTreeMap<OverlayId, Overlay>) {
        self.active
            .retain(|id| overlays.get(id).is_some_and(|overlay| overlay.locked));
    }

    /// Clears all overlays regardless of lock state (used by "Clear All").
    pub fn clear_all(&mut self) {
        self.active.clear();
    }

    /// Returns active overlay IDs in draw order.
    pub fn active_ids(&self) -> &[OverlayId] {
        &self.active
    }
}
