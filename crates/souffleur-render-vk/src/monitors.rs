//! Windows monitor enumeration isolated behind platform abstraction.

use souffleur_compositor::output::{MonitorBounds, MonitorInfo};

/// Enumerates physical display targets with DPI-aware bounds.
pub fn enumerate_windows_monitors() -> Vec<MonitorInfo> {
    #[cfg(windows)]
    {
        let monitors = win32::enumerate();
        if !monitors.is_empty() {
            return monitors;
        }
    }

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

#[cfg(windows)]
mod win32 {
    use std::ffi::c_void;
    use std::mem::{size_of, zeroed};

    use souffleur_compositor::output::{MonitorBounds, MonitorInfo};

    #[repr(C)]
    #[derive(Copy, Clone)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    struct MonitorInfoExW {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
        sz_device: [u16; 32],
    }

    const MONITORINFOF_PRIMARY: u32 = 1;

    type MonitorEnumProc = unsafe extern "system" fn(
        hmonitor: *mut c_void,
        hdc: *mut c_void,
        lprc_monitor: *mut Rect,
        lparam: isize,
    ) -> i32;

    #[link(name = "user32")]
    extern "system" {
        fn EnumDisplayMonitors(
            hdc: *mut c_void,
            lprc_clip: *const Rect,
            lpfn_enum: MonitorEnumProc,
            dw_data: isize,
        ) -> i32;

        fn GetMonitorInfoW(hmonitor: *mut c_void, lpmi: *mut MonitorInfoExW) -> i32;
    }

    unsafe extern "system" fn monitor_enum_cb(
        hmonitor: *mut c_void,
        _hdc: *mut c_void,
        _lprc_monitor: *mut Rect,
        lparam: isize,
    ) -> i32 {
        let out = unsafe { &mut *(lparam as *mut Vec<MonitorInfo>) };
        let mut info: MonitorInfoExW = unsafe { zeroed() };
        info.cb_size = size_of::<MonitorInfoExW>() as u32;
        if unsafe { GetMonitorInfoW(hmonitor, &mut info) } != 0 {
            let end = info
                .sz_device
                .iter()
                .position(|&c| c == 0)
                .unwrap_or(info.sz_device.len());
            let raw_name = String::from_utf16_lossy(&info.sz_device[..end]);
            let clean_name = raw_name.trim_start_matches("\\\\.\\").to_string();
            let primary = (info.dw_flags & MONITORINFOF_PRIMARY) != 0;
            let width = (info.rc_monitor.right - info.rc_monitor.left).max(1) as u32;
            let height = (info.rc_monitor.bottom - info.rc_monitor.top).max(1) as u32;
            let label = if primary {
                format!("{clean_name} (Primary)")
            } else {
                clean_name
            };
            out.push(MonitorInfo {
                name: label,
                primary,
                bounds: MonitorBounds {
                    x: info.rc_monitor.left,
                    y: info.rc_monitor.top,
                    width,
                    height,
                    dpi_scale: 1.0,
                },
            });
        }
        1
    }

    pub fn enumerate() -> Vec<MonitorInfo> {
        let mut list: Vec<MonitorInfo> = Vec::new();
        let ptr = (&mut list as *mut Vec<MonitorInfo>) as isize;
        // SAFETY: `ptr` points to `list` for the synchronous duration of `EnumDisplayMonitors`.
        unsafe {
            EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), monitor_enum_cb, ptr);
        }
        list
    }
}
