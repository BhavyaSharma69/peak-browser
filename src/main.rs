#![cfg_attr(not(target_os = "macos"), allow(dead_code))]
#![recursion_limit = "1024"]

mod core;
mod look;
mod splash;
mod start;
mod study;
mod theme;
mod vault;
#[cfg(target_os = "macos")]
mod mac;

fn main() {
    #[cfg(target_os = "macos")]
    mac::run();
    #[cfg(not(target_os = "macos"))]
    eprintln!("Peak only runs on macOS.");
}
