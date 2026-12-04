plugins {
    id("com.android.application")
}

android {
    namespace = "lab.esaaraujo.reborn338"
    compileSdk = 34

    defaultConfig {
        applicationId = "lab.esaaraujo.reborn338"
        minSdk = 24
        targetSdk = 34
        versionCode = 1
        versionName = "1.0"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
        }
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
}
