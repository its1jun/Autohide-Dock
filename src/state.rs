use std::{env, fs, path::PathBuf};

// Remembers the user's own auto-hide setting while this tool is running. If the
// process is killed (Task Manager, crash, power loss) the file stays behind, so the
// next start still knows what to restore instead of mistaking "hidden by us" for
// the user's preference.
fn dir() -> Option<PathBuf> {
    Some(PathBuf::from(env::var_os("LOCALAPPDATA")?).join("dock-autohide"))
}

fn file() -> Option<PathBuf> {
    Some(dir()?.join("original-autohide"))
}

/// Keeps the last startup error; the process has no console to print it to.
pub fn log(message: &str) {
    if let Some(dir) = dir() {
        let _ = fs::create_dir_all(&dir);
        let _ = fs::write(dir.join("error.log"), message);
    }
}

/// The saved setting, if a valid file exists. Only "0"/"1" are trusted; an empty or
/// torn file (e.g. power loss) counts as unsaved.
pub fn saved() -> Option<bool> {
    match fs::read_to_string(file()?).ok().as_deref().map(str::trim) {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    }
}

/// The setting to restore on exit. A leftover file wins over `current`.
pub fn original(current: bool) -> bool {
    let Some(file) = file() else { return current };
    if let Some(saved) = saved() {
        return saved;
    }
    if let Some(dir) = file.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let temp = file.with_extension("tmp");
    if fs::write(&temp, if current { "1" } else { "0" }).is_ok() {
        let _ = fs::rename(&temp, &file);
    }
    current
}

/// Call after the taskbar has been restored on a normal exit.
pub fn clear() {
    if let Some(file) = file() {
        let _ = fs::remove_file(file);
    }
}
