# Chapter 5: Run it

You do not have to build anything to try a finished pet. Download the app from [Releases](https://github.com/etiyar/My-fellows/releases/latest), pack your pet into a `.karakter` file ([Chapter 8](08-karakter-ekle.md)) and drop it into the `karakterler` folder next to the app, or drag it onto the settings window.

## Build it yourself

1. Windows: install Rust (`winget install Rustlang.Rustup`) and the Visual Studio C++ Build Tools.
2. Run `kod\build.bat`. The app lands in `kod\dagitim\` with the `kediler` folder next to it.
3. Start `MyFellows.exe`. Every folder in `kediler/` that has `paketler/temel/runtime.json` becomes a pet. Two pets, five pets, one pet: it does not matter.
4. Open the tray menu, then Settings. Each pet has its own page: temperament and which behaviours it may do.

To try a pet without the desktop: `cargo run -p kedi-onizleme` writes a short frame sequence for all pets, and `cargo test -p kedi-core` runs the engine tests (they also check that a pack with only two clips behaves).

## Test mode

Test mode shortens all timers and writes `kedi_test.log` next to the app. Use it when a clip never seems to play: the log says what the engine chose and which clips it could not find.

## Other systems

The core (`kod/kedi-core`) knows nothing about Windows. A shell for another system needs a transparent always-on-top window, a way to draw RGBA frames and mouse input. There are two today: Windows (`kod/kedi-win`) and an Android live wallpaper (`kod/kedi-android`). macOS and KDE are ideas for later. Put new behaviour into the core, so every system gets it.
