# My Fellows (Android)

The Android live wallpaper. The Rust engine (`kod/kedi-android`) draws the strip the pets live in. The Kotlin code in this folder puts it on the home screen.

## Build

It is built in CI only (`.github/workflows/android.yml`): Rust tests, `cargo-ndk` for `libkedi_android.so` (arm64-v8a), then `gradle assembleRelease`. The APK is kept for 30 days as the artifact `MyFellows-apk`. There is no Gradle wrapper; CI uses its own `gradle`.

<!-- Versions: AGP 8.7.3 needs Gradle 8.9 or newer, Kotlin 2.0.21 works with this AGP, compileSdk 35 is supported by AGP 8.7.x, JDK 17 is required. If Gradle on ubuntu-latest falls below that, lower the versions in build.gradle.kts together. -->

## Install

1. Download the APK from [Releases](https://github.com/etiyar/My-fellows/releases?q=android&expanded=true).
2. Open it on the phone and allow installing from this source.
3. Open "My Fellows" and set it as the wallpaper.

## Names that must not change

The application id is `com.etiyar.kedimasaustu`, from the app's first name. Changing it would make Android treat the app as a new one, and settings would be lost.

## Signing key

`kedi-imza.jks` (alias `kedi`, password `kedikedi`) is a public hobby key. It gives no security. It only lets every version install over the previous one. Debug and release builds both use it.
