//! Physical monitor and broadcast output configuration types.

use serde::{Deserialize, Serialize};
use souffleur_core::ids::OutputId;

use crate::style::OutputStyle;

/// DPI-aware bounds for a physical monitor.
#[derive(Copy, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonitorBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub dpi_scale: f32,
}

impl MonitorBounds {
    /// Returns physical pixel dimensions scaled by `dpi_scale`.
    pub fn physical_size(&self) -> (u32, u32) {
        let scale = self.dpi_scale.max(0.25);
        (
            (self.width as f32 * scale).round().max(1.0) as u32,
            (self.height as f32 * scale).round().max(1.0) as u32,
        )
    }
}

/// Discovered physical monitor descriptor.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MonitorInfo {
    pub name: String,
    pub primary: bool,
    pub bounds: MonitorBounds,
}

/// Destination target for a live output.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload", rename_all = "snake_case")]
pub enum OutputTargetKind {
    PhysicalDisplay {
        monitor_name: String,
        bounds: MonitorBounds,
        always_on_top: bool,
        identify_overlay: bool,
    },
    BroadcastAlpha {
        key_fill: bool,
        premultiplied_alpha: bool,
    },
}

/// Configured live output destination bound to an [`OutputStyle`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OutputConfig {
    pub id: OutputId,
    pub name: String,
    pub enabled: bool,
    pub style: OutputStyle,
    pub target: OutputTargetKind,
}
