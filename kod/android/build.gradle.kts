// Surum uyumu (bkz. README.md): AGP 8.7.3 icin Gradle 8.9 ya da uzeri gerekir.
// Kotlin 2.0.21 bu AGP ile uyumludur. CI'daki sistem Gradle'i 8.x olmali.
plugins {
    id("com.android.application") version "8.7.3" apply false
    id("org.jetbrains.kotlin.android") version "2.0.21" apply false
}
