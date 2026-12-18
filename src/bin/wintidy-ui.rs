#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
#[path = "../desktop/mod.rs"]
mod desktop;

#[cfg(windows)]
fn main() -> std::process::ExitCode {
    desktop::run()
}

#[cfg(not(windows))]
fn main() -> std::process::ExitCode {
    eprintln!("WinTidy Desktop requires Windows 11.");
    std::process::ExitCode::FAILURE
}
