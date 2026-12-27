use std::{cell::Cell, ptr::null_mut};

use windows_sys::Win32::Foundation::HWND;

use crate::{detect, state, taskbar};

// Everything runs on the thread that owns the window, so `Cell` is enough. It is a
// thread-local because the window event callback has no context pointer.
pub struct App {
    pub window: Cell<HWND>,
    pub taskbar: Cell<HWND>,
    pub taskbar_created: Cell<u32>,
    pub current: Cell<bool>,
    pub original: Cell<Option<bool>>,
    pub last_event: Cell<u64>,
    pub armed_at: Cell<u64>,
    pub debounce_armed: Cell<bool>,
}

thread_local! {
    pub static APP: App = const {
        App {
            window: Cell::new(null_mut()),
            taskbar: Cell::new(null_mut()),
            taskbar_created: Cell::new(0),
            current: Cell::new(false),
            original: Cell::new(None),
            last_event: Cell::new(0),
            armed_at: Cell::new(0),
            debounce_armed: Cell::new(false),
        }
    };
}

impl App {
    /// Picks up the (new) taskbar window. Called at startup and on `TaskbarCreated`.
    pub fn attach(&self) {
        let Some(taskbar) = taskbar::hwnd() else { return };
        let current = taskbar::autohide(taskbar);
        if self.original.get().is_none() {
            self.original.set(Some(state::original(current)));
        }
        self.taskbar.set(taskbar);
        self.current.set(current);
        self.evaluate();
    }

    // Errors are not fatal here (e.g. Explorer restarting); the next event or fallback tick tries again.
    pub fn evaluate(&self) {
        let taskbar = self.taskbar.get();
        let Some(height) = taskbar::height(taskbar) else { return };
        let wanted = detect::reaches_taskbar(height);
        if wanted != self.current.get() {
            taskbar::set_autohide(taskbar, wanted);
            // SHAppBarMessage gives no usable result for ABM_SETSTATE; read the state back instead.
            self.current.set(taskbar::autohide(taskbar));
        }
    }

    // Looks the taskbar up again: the cached window may belong to an Explorer that has exited.
    pub fn restore(&self) {
        if let (Some(original), Some(taskbar)) = (self.original.get(), taskbar::hwnd()) {
            taskbar::set_autohide(taskbar, original);
        }
    }
}

/// Applies a leftover saved setting (the process was killed) and removes the file.
pub fn restore_saved() {
    if let (Some(original), Some(taskbar)) = (state::saved(), taskbar::hwnd()) {
        taskbar::set_autohide(taskbar, original);
        state::clear();
    }
}
