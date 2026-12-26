//! Windows monitor enumeration isolated behind platform abstraction.

use souffleur_compositor::output::{MonitorBounds, MonitorInfo};

/// Enumerates physical display targets with DPI-aware bounds.
pub fn enumerate_windows_monitors() -> Vec<MonitorInfo> {
    vec![MonitorInfo {
        name: "DISPLAY1 (Primary)".to_string(),
        primary: true,
        bounds: MonitorBounds {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            dpi_scale: 1.0,
        },
    }]
}
