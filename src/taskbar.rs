use std::{mem::zeroed, ptr::null};

use windows_sys::{
    w,
    Win32::{
        Foundation::{HWND, RECT},
        UI::{
            Shell::{ABM_GETSTATE, ABM_SETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage},
            WindowsAndMessaging::{FindWindowW, GetWindowRect},
        },
    },
};

pub fn hwnd() -> Option<HWND> {
    let hwnd = unsafe { FindWindowW(w!("Shell_TrayWnd"), null()) };
    if hwnd.is_null() {
        return None;
    }
    Some(hwnd)
}

fn app_bar(hwnd: HWND) -> APPBARDATA {
    let mut data: APPBARDATA = unsafe { zeroed() };
    data.cbSize = size_of::<APPBARDATA>() as u32;
    data.hWnd = hwnd;
    data
}

fn state(hwnd: HWND) -> u32 {
    let mut data = app_bar(hwnd);
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) as u32 }
}

pub fn autohide(hwnd: HWND) -> bool {
    state(hwnd) & ABS_AUTOHIDE != 0
}

pub fn set_autohide(hwnd: HWND, on: bool) {
    let state = state(hwnd);
    let mut data = app_bar(hwnd);
    data.lParam = (if on { state | ABS_AUTOHIDE } else { state & !ABS_AUTOHIDE }) as isize;
    unsafe { SHAppBarMessage(ABM_SETSTATE, &mut data) };
}

pub fn height(hwnd: HWND) -> Option<i32> {
    let mut rect: RECT = unsafe { zeroed() };
    if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
        return None;
    }
    Some(rect.bottom - rect.top)
}
