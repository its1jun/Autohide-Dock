// No console window: the tool runs silently in the background.
#![windows_subsystem = "windows"]

mod app;
mod detect;
mod hooks;
mod process;
mod state;
mod taskbar;
mod window;

use std::{env, process::ExitCode};

fn main() -> ExitCode {
    // `dock-autohide --stop` asks the running instance to restore the taskbar and exit.
    if env::args_os().any(|arg| arg == "--stop") {
        return if window::stop() { ExitCode::SUCCESS } else { ExitCode::FAILURE };
    }

    // `dock-autohide --restore` undoes what a killed instance left behind (used by uninstall).
    if env::args_os().any(|arg| arg == "--restore") {
        app::restore_saved();
        return ExitCode::SUCCESS;
    }

    match window::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            state::log(error);
            ExitCode::FAILURE
        }
    }
}
