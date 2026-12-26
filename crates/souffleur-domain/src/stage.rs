//! Stage confidence layout definitions for physical stage monitors.

use serde::{Deserialize, Serialize};
use souffleur_core::ids::{ItemId, StageLayoutId, TimerId};

use crate::color::Rect;

/// Core stage display item types.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum StageItemKind {
    CurrentSlide,
    NextSlide,
    SlideNotes,
    ActiveTimer { timer_id: Option<TimerId> },
    WallClock,
    StageMessage,
}

/// Positioned item on a [`StageLayout`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageItem {
    pub id: ItemId,
    pub bounds: Rect,
    pub kind: StageItemKind,
}

/// Configurable stage confidence layout.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StageLayout {
    pub id: StageLayoutId,
    pub name: String,
    pub items: Vec<StageItem>,
}

impl StageLayout {
    /// Creates a starter stage layout containing all core stage confidence items.
    pub fn default_confidence(name: impl Into<String>) -> Self {
        Self {
            id: StageLayoutId::new(),
            name: name.into(),
            items: vec![
                StageItem {
                    id: ItemId::new(),
                    bounds: Rect::new(40.0, 40.0, 1120.0, 620.0),
                    kind: StageItemKind::CurrentSlide,
                },
                StageItem {
                    id: ItemId::new(),
                    bounds: Rect::new(1200.0, 40.0, 680.0, 400.0),
                    kind: StageItemKind::NextSlide,
                },
                StageItem {
                    id: ItemId::new(),
                    bounds: Rect::new(1200.0, 460.0, 680.0, 200.0),
                    kind: StageItemKind::SlideNotes,
                },
                StageItem {
                    id: ItemId::new(),
                    bounds: Rect::new(40.0, 700.0, 520.0, 160.0),
                    kind: StageItemKind::ActiveTimer { timer_id: None },
                },
                StageItem {
                    id: ItemId::new(),
                    bounds: Rect::new(600.0, 700.0, 560.0, 160.0),
                    kind: StageItemKind::WallClock,
                },
                StageItem {
                    id: ItemId::new(),
                    bounds: Rect::new(40.0, 890.0, 1840.0, 150.0),
                    kind: StageItemKind::StageMessage,
                },
            ],
        }
    }
}
