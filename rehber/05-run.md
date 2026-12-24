# Chapter 5: Run it

You do not have to build anything. Download the app from [Releases](https://github.com/etiyar/My-fellows/releases/latest).

## Install a `.karakter` file

The file is a zip that holds only the finished pet. Use one of these:

- Windows: drag it onto the settings window.
- Windows: put it in the `karakterler` folder next to the app. The "Add character" button in the settings opens that folder.
- Android: in the settings, under "Add character", tap the button that picks a file.

The pet appears within seconds, without a restart. If the pet is already installed and the file holds a different version, the settings ask "Update?". Your settings stay, and the Windows app keeps the previous version in the `onceki` folder. The app refuses files with unexpected contents, never overwrites a character without asking, and logs the reason when it refuses.

Only install files from people you trust. The check is strict, but the pictures inside are someone else's work. Respect their licence.

## Build it yourself

1. Windows: install Rust (`winget install Rustlang.Rustup`) and the Visual Studio C++ Build Tools.
2. Run `kod\build.bat`. The app lands in `kod\dagitim\` with the `kediler` folder next to it.
3. Start `MyFellows.exe`. Every folder in `kediler/` that has `paketler/temel/runtime.json` becomes a pet, however many there are.
4. Open the tray menu, then Settings. Each pet has its own page: temperament and which behaviours it may do.

To try a pet without the desktop: `cargo run -p kedi-onizleme` writes a short frame sequence for all pets. `cargo test -p kedi-core` runs the engine tests, which also check that a pack with only two clips behaves.

## Test mode

Test mode shortens all timers and writes `kedi_test.log` next to the app. Use it when a clip never seems to play. The log says what the engine chose and which clips it could not find.

## Other systems

The core (`kod/kedi-core`) knows nothing about Windows. Another system needs a transparent window that stays on top, a way to draw frames, and mouse input. There are two today: Windows (`kod/kedi-win`) and an Android live wallpaper (`kod/kedi-android`). macOS and KDE are ideas for later. New behaviour goes into the core, so every system gets it.
