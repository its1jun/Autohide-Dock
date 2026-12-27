use std::ptr::null_mut;

use windows_sys::Win32::{
    Foundation::HWND,
    System::SystemInformation::GetTickCount64,
    UI::{
        Accessibility::{HWINEVENTHOOK, SetWinEventHook},
        WindowsAndMessaging::{
            EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE,
            EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_MINIMIZEEND, EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MOVESIZEEND,
            KillTimer, OBJID_WINDOW, SetTimer, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
        },
    },
};

use crate::{app::APP, process::check};

// Window events only (re)start the debounce timer; the check runs once things settle.
const DEBOUNCE_MS: u32 = 150;
// A window that never stops sending events must not postpone the check forever.
const MAX_WAIT_MS: u64 = 1000;
pub const DEBOUNCE_TIMER: usize = 1;
const EVENT_RANGES: [(u32, u32); 6] = [
    (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
    (EVENT_SYSTEM_MOVESIZEEND, EVENT_SYSTEM_MOVESIZEEND),
    (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
    (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE),
    (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
    (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
];

pub fn install() -> Result<(), &'static str> {
    for (min, max) in EVENT_RANGES {
        let flags = WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS;
        let hook = unsafe { SetWinEventHook(min, max, null_mut(), Some(on_event), 0, 0, flags) };
        check(!hook.is_null(), "cannot install window event hook")?;
    }
    Ok(())
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    // Caret and cursor events share these event ids; only window events matter.
    if object == OBJID_WINDOW {
        // Events can arrive hundreds of times per second: record the time and arm the timer once.
        APP.with(|app| {
            // The taskbar slides around on its own in auto-hide; that never changes the result.
            if hwnd == app.taskbar.get() {
                return;
            }
            let now = unsafe { GetTickCount64() };
            app.last_event.set(now);
            if !app.debounce_armed.replace(true) {
                app.armed_at.set(now);
                unsafe { SetTimer(app.window.get(), DEBOUNCE_TIMER, DEBOUNCE_MS, None) };
            }
        });
    }
}

/// Handles the debounce timer: evaluates once no event arrived for `DEBOUNCE_MS`,
/// or `MAX_WAIT_MS` after the timer was first armed.
pub fn debounce_fired(hwnd: HWND) {
    APP.with(|app| {
        let now = unsafe { GetTickCount64() };
        let idle = now - app.last_event.get();
        if idle < DEBOUNCE_MS as u64 && now - app.armed_at.get() < MAX_WAIT_MS {
            unsafe { SetTimer(hwnd, DEBOUNCE_TIMER, DEBOUNCE_MS - idle as u32, None) };
        } else {
            unsafe { KillTimer(hwnd, DEBOUNCE_TIMER) };
            app.debounce_armed.set(false);
            app.evaluate();
        }
    });
}
