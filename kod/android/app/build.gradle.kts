plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

android {
    namespace = "com.etiyar.kedimasaustu"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.etiyar.kedimasaustu"
        minSdk = 26
        targetSdk = 35
        versionCode = 18
        versionName = "0.10.0"
        ndk {
            abiFilters += "arm64-v8a"
        }
    }

    // Herkese acik hobi anahtari: guvenlik degil, guncelleme ustune yuklensin diye.
    signingConfigs {
        create("kedi") {
            storeFile = rootProject.file("kedi-imza.jks")
            storeType = "pkcs12"
            storePassword = "kedikedi"
            keyAlias = "kedi"
            keyPassword = "kedikedi"
        }
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            signingConfig = signingConfigs.getByName("kedi")
        }
        debug {
            signingConfig = signingConfigs.getByName("kedi")
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    kotlinOptions {
        jvmTarget = "17"
    }

    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")
        }
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
}
