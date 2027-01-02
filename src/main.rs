#![cfg_attr(not(target_os = "macos"), allow(dead_code))]
#![cfg_attr(windows, windows_subsystem = "windows")]
#![recursion_limit = "1024"]

mod core;
mod desk;
mod habits;
mod ics;
mod look;
mod splash;
mod start;
mod study;
mod theme;
mod tour;
mod vault;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod win;

fn main() {
    #[cfg(target_os = "macos")]
    mac::run();
    #[cfg(windows)]
    win::run();
    #[cfg(not(any(windows, target_os = "macos")))]
    eprintln!("Peak runs on macOS and Windows.");
}
