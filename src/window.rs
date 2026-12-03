use std::{
    mem::zeroed,
    ptr::{null, null_mut},
};

use windows_sys::{
    w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, FindWindowW,
            GetMessageW, IsWindow, MSG, PostMessageW, PostQuitMessage, RegisterClassW,
            RegisterWindowMessageW, SetCoalescableTimer, TranslateMessage, WM_CLOSE, WM_DESTROY,
            WM_ENDSESSION, WM_TIMER, WNDCLASSW,
        },
    },
};

use crate::{
    app::{APP, App},
    hooks::{self, DEBOUNCE_TIMER},
    process::{self, check},
    state,
};

// Safety net for missed events and for a taskbar that disappeared.
const FALLBACK_MS: u32 = 60_000;
// Lets Windows batch this timer's wake-up with others; the debounce timer stays exact.
const FALLBACK_TOLERANCE_MS: u32 = 1000;
const FALLBACK_TIMER: usize = 2;

/// Runs until the hidden window is closed (`--stop`) or the session ends.
pub fn run() -> Result<(), &'static str> {
    if !process::init()? {
        return Ok(());
    }

    // `panic = "abort"` skips the normal exit path; make the taskbar visible again before dying.
    std::panic::set_hook(Box::new(|_| APP.with(App::restore)));

    create_window()?;
    hooks::install()?;
    // At logon this can start before Explorer has created the taskbar; `TaskbarCreated`
    // (or the fallback timer) attaches later.
    APP.with(App::attach);
    message_loop();

    APP.with(|app| {
        app.restore();
        // Without a saved setting we never touched the taskbar; keep any leftover file.
        if app.original.get().is_some() {
            state::clear();
        }
    });
    Ok(())
}

/// Asks the running instance to restore the taskbar and exit. False if none is running.
pub fn stop() -> bool {
    let hwnd = unsafe { FindWindowW(w!("DockAutohideWindow"), null()) };
    !hwnd.is_null() && unsafe { PostMessageW(hwnd, WM_CLOSE, 0, 0) } != 0
}

fn create_window() -> Result<(), &'static str> {
    unsafe {
        let taskbar_created = RegisterWindowMessageW(w!("TaskbarCreated"));
        check(taskbar_created != 0, "cannot register TaskbarCreated message")?;
        APP.with(|app| app.taskbar_created.set(taskbar_created));

        let instance = GetModuleHandleW(null());
        let mut class: WNDCLASSW = zeroed();
        class.lpfnWndProc = Some(window_proc);
        class.hInstance = instance;
        class.lpszClassName = w!("DockAutohideWindow");
        check(RegisterClassW(&class) != 0, "cannot register window class")?;

        // Never shown, but it has to be a top-level window to receive the
        // logoff/shutdown notifications (message-only windows do not).
        let hwnd = CreateWindowExW(
            0,
            w!("DockAutohideWindow"),
            w!("dock-autohide"),
            0,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        check(!hwnd.is_null(), "cannot create window")?;
        APP.with(|app| app.window.set(hwnd));
        let timer = SetCoalescableTimer(hwnd, FALLBACK_TIMER, FALLBACK_MS, None, FALLBACK_TOLERANCE_MS);
        check(timer != 0, "cannot start timer")?;
    }
    Ok(())
}

fn message_loop() {
    unsafe {
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    APP.with(|app| match msg {
        WM_TIMER => {
            match wparam {
                DEBOUNCE_TIMER => hooks::debounce_fired(hwnd),
                FALLBACK_TIMER => {
                    if IsWindow(app.taskbar.get()) == 0 {
                        app.attach();
                    } else {
                        app.evaluate();
                    }
                }
                _ => {}
            }
            0
        }
        _ if msg == app.taskbar_created.get() => {
            app.attach();
            0
        }
        // Logoff/shutdown: the process may be terminated right after this returns,
        // so restore here. The state file is kept on purpose; see state.rs.
        WM_ENDSESSION => {
            if wparam != 0 {
                app.restore();
            }
            0
        }
        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    })
}
