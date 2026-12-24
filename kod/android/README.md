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

`kedi-imza.jks` (alias `kedi`, password `kedikedi`) is a public hobby key. It gives no security: Gradle uses it so that the build works for everyone.

Releases move to a private key with Android key rotation (APK Signature Scheme v3), so the app still installs over older versions. Android 8 keeps seeing the hobby key.

1. On your own computer run `make-signing-key.ps1` (Windows). It writes the key and prints what to do next.
2. Add the repository secrets `ANDROID_KEYSTORE_BASE64` and `ANDROID_KEYSTORE_PASSWORD`. `sign-rotated.sh` then signs in CI.
   They are two separate secrets, and both stay: the first holds the text of `keystore-base64.txt`, the second the password. GitHub never shows a saved value again.
3. Before the first release with the private key, save the printed fingerprint as `new-cert.sha256`. From then on a release without the right key fails.

The key and its password never go into the repository. If they are lost, users have to uninstall the app before the next version.

## In-app update

**Check for updates** on the settings screen reads the repository's release list, takes the newest `android-v*` package, checks its SHA-256 against the one GitHub reports and hands it to Android's installer. The first time, Android asks to allow installs from this app. Every install needs a confirmation on the phone. The app uses the network only when this button is tapped.
