# Building and running on Windows

## Once: install Rust

1. Open PowerShell and run `winget install Rustlang.Rustup`.
2. If you do not have the Visual Studio Build Tools: `winget install Microsoft.VisualStudio.2022.BuildTools`, and choose "Desktop development with C++".
3. Open a new PowerShell. `rustc --version` should print a version.

## Build

Double-click `kod\build.bat`. The result is `kod\dagitim\MyFellows.exe`, with the `kediler` folder next to it. If it fails, look at `kod\build.log`.

## Run

Start `MyFellows.exe`. The pets walk along the taskbar and an icon appears in the system tray.

- A click on the tray icon opens the settings. A right click opens a small menu: pets, modes, editing objects, pause, hide, update, quit.
- Rest the cursor on a pet to stroke it. Hold the left button to pick it up.
- The pets hide while an app is full screen and while the screen is locked.
- Settings are saved in `kedi_ayarlar.json` next to the app. If something goes wrong, look at `kedi.log` in the same place.

The Windows shell cannot be built on Linux. The core can: `cargo test -p kedi-core`.
