plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
}

// The licence texts of the repository travel inside the app. The settings screen shows them.
val licenceAssets = layout.buildDirectory.dir("licence-assets")
val copyLicences by tasks.registering(Copy::class) {
    from(listOf("LICENSE", "LICENSE-ART.md", "NOTICE.md").map { rootProject.file("../../$it") })
    into(licenceAssets.map { it.dir("licences") })
}
tasks.named("preBuild") { dependsOn(copyLicences) }

android {
    namespace = "com.etiyar.kedimasaustu"
    compileSdk = 35

    defaultConfig {
        applicationId = "com.etiyar.kedimasaustu"
        minSdk = 26
        targetSdk = 35
        versionCode = 22
        versionName = "0.13.0"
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
            assets.srcDir(licenceAssets)
        }
    }
}

dependencies {
    implementation("androidx.core:core-ktx:1.13.1")
}
