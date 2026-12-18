plugins { id("com.android.application"); id("org.jetbrains.kotlin.android") }
android {
    namespace = "dev.viture.keyboard"
    compileSdk = 35
    defaultConfig { applicationId = "dev.viture.keyboard"; minSdk = 26; targetSdk = 35; versionCode = 1; versionName = "0.1.0" }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    kotlinOptions { jvmTarget = "17" }
}

// Opt in after tools/build-rust-android.sh; diagnostic build needs no NDK.
if (providers.gradleProperty("nativeEngine").orNull == "true") {
    android {
        defaultConfig { ndk { abiFilters += "arm64-v8a" } }
        externalNativeBuild { cmake { path = file("src/main/cpp/CMakeLists.txt"); version = "3.22.1" } }
    }
}
