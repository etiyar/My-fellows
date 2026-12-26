//! My Fellows on macOS: a see-through window at the bottom of the screen, one for the toy, a menu bar item and the
//! settings window. What the pets do and how everything looks comes from `kedi_core` (`desk`, `panel`).
#[cfg(target_os = "macos")]
mod shell;
#[cfg(unix)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod system;
#[cfg(unix)]
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
mod update;

fn main() {
    #[cfg(target_os = "macos")]
    shell::run();
    #[cfg(not(target_os = "macos"))]
    eprintln!("This program is for macOS.");
}
