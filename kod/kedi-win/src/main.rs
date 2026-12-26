#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(not(windows))]
fn main() {
    eprintln!("kedi-win yalnızca Windows için derlenir.");
}

mod gomulu;
mod klasor;

#[cfg(windows)]
mod autostart;
#[cfg(windows)]
mod meter;
#[cfg(windows)]
mod settings_win;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod tray_menu;
#[cfg(windows)]
mod watch;
#[cfg(windows)]
mod window;

#[cfg(windows)]
mod app;

#[cfg(windows)]
fn main() {
    app::run();
}
