use std::{ffi::c_void, mem::zeroed};

use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    Graphics::{
        Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
        Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    },
    UI::WindowsAndMessaging::{
        EnumWindows, GWL_EXSTYLE, GetClassNameW, GetWindowLongW, GetWindowRect, IsIconic,
        IsWindowVisible, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
    },
};

const TOLERANCE: i32 = 8;
const IGNORED_CLASSES: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

struct Search {
    taskbar_height: i32,
    found: bool,
}

pub fn fills_vertically(taskbar_height: i32) -> bool {
    let mut search = Search { taskbar_height, found: false };
    unsafe { EnumWindows(Some(visit), &mut search as *mut Search as LPARAM) };
    search.found
}

unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> i32 {
    let search = &mut *(lparam as *mut Search);
    // Ordered cheapest first: most windows are rejected before any DWM call or allocation.
    if is_app_window(hwnd)
        && spans_height(hwnd, search.taskbar_height)
        && !is_cloaked(hwnd)
        && !is_shell_window(hwnd)
    {
        search.found = true;
        return 0;
    }
    1
}

fn is_app_window(hwnd: HWND) -> bool {
    unsafe {
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 {
            return false;
        }

        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        ex_style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) == 0
    }
}

fn is_cloaked(hwnd: HWND) -> bool {
    let mut cloaked: u32 = 0;
    let hr = unsafe { DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, &mut cloaked as *mut u32 as *mut c_void, 4) };
    hr == 0 && cloaked != 0
}

// Compares UTF-16 directly to avoid a String allocation. The buffer fits the longest ignored
// name; a longer class name is truncated and so matches none of them.
fn is_shell_window(hwnd: HWND) -> bool {
    let mut name = [0u16; 32];
    let len = unsafe { GetClassNameW(hwnd, name.as_mut_ptr(), name.len() as i32) } as usize;
    let class = &name[..len];
    IGNORED_CLASSES
        .iter()
        .any(|c| c.len() == class.len() && c.bytes().zip(class).all(|(a, &b)| u16::from(a) == b))
}

fn spans_height(hwnd: HWND, taskbar_height: i32) -> bool {
    unsafe {
        let mut monitor: MONITORINFO = zeroed();
        monitor.cbSize = size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut monitor) == 0 {
            return false;
        }
        let (top, bottom) = (monitor.rcMonitor.top, monitor.rcMonitor.bottom);

        // The window rectangle contains the DWM frame, so a window failing here cannot
        // pass the exact check below; this skips the DWM call for most windows.
        let mut rect: RECT = zeroed();
        if GetWindowRect(hwnd, &mut rect) == 0 || !spans(rect.top, rect.bottom, top, bottom, taskbar_height) {
            return false;
        }

        let mut frame: RECT = zeroed();
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut frame as *mut RECT as *mut c_void,
            size_of::<RECT>() as u32,
        );
        hr == 0 && spans(frame.top, frame.bottom, top, bottom, taskbar_height)
    }
}

fn spans(top: i32, bottom: i32, monitor_top: i32, monitor_bottom: i32, taskbar_height: i32) -> bool {
    top <= monitor_top + TOLERANCE && bottom >= monitor_bottom - taskbar_height - TOLERANCE
}

#[cfg(test)]
mod tests {
    use super::spans;

    #[test]
    fn maximized_window_spans_with_taskbar_visible() {
        assert!(spans(0, 1032, 0, 1080, 48));
    }

    #[test]
    fn maximized_window_spans_with_taskbar_hidden() {
        assert!(spans(0, 1080, 0, 1080, 48));
    }

    #[test]
    fn small_window_does_not_span() {
        assert!(!spans(200, 700, 0, 1080, 48));
    }

    #[test]
    fn window_not_reaching_top_does_not_span() {
        assert!(!spans(300, 1032, 0, 1080, 48));
    }
}
