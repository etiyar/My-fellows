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

    // Releases are signed with a private key held in CI secrets (MF_KEYSTORE, MF_KEYSTORE_PASSWORD).
    // Without them (local and pull request builds) the old public key is used; those are not published.
    val privateKey = System.getenv("MF_KEYSTORE")?.takeIf { it.isNotBlank() }
    signingConfigs {
        create("kedi") {
            storeFile = if (privateKey != null) file(privateKey) else rootProject.file("kedi-imza.jks")
            storeType = "pkcs12"
            storePassword = if (privateKey != null) System.getenv("MF_KEYSTORE_PASSWORD") else "kedikedi"
            keyAlias = if (privateKey != null) "myfellows" else "kedi"
            keyPassword = storePassword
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
