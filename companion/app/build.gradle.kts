plugins {
    id("com.android.application")
    kotlin("android")
}

// release signing comes from tools/make-release.ps1 (-PtidytagKeystore=... from the user's own
// %USERPROFILE%\.tidytag\release.properties); the key never lives in the repository
val keystore = providers.gradleProperty("tidytagKeystore").orNull

android {
    namespace = "dk.tidytag.companion"
    compileSdk = 35
    defaultConfig {
        applicationId = "dk.tidytag.companion"
        minSdk = 30
        targetSdk = 35
        val version = providers.gradleProperty("appVersion").orNull ?: "1.0"
        versionName = version
        // Android installs an update only if this does not go down: 2.1.0 -> 20100 (old builds were 1)
        versionCode = version.split('.').map { it.toIntOrNull() ?: 0 }.let { v ->
            v.getOrElse(0) { 0 } * 10000 + v.getOrElse(1) { 0 } * 100 + v.getOrElse(2) { 0 }
        }
    }
    signingConfigs {
        if (keystore != null) create("release") {
            storeFile = file(keystore)
            storePassword = providers.gradleProperty("tidytagStorePassword").get()
            keyAlias = providers.gradleProperty("tidytagKeyAlias").get()
            keyPassword = providers.gradleProperty("tidytagKeyPassword").get()
        }
    }
    buildTypes {
        release {
            isMinifyEnabled = false
            if (keystore != null) signingConfig = signingConfigs.getByName("release")
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    kotlinOptions { jvmTarget = "17" }
    packaging { resources.excludes += "META-INF/*" }
}

dependencies {
    implementation(project(":core"))
}
