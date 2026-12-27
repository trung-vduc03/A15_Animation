plugins {
    id("com.android.application")
    kotlin("android")
}

android {
    namespace = "dev.a15anim.hook"
    compileSdk = 35 // nâng lên SDK thật của Android 16 khi bạn build, nếu đã có trên máy

    defaultConfig {
        applicationId = "dev.a15anim.hook"
        minSdk = 29 // khớp yêu cầu tối thiểu Encore Tweaks (Android 10) để không giới hạn thêm
        targetSdk = 35
        versionCode = 1
        versionName = "0.1.0"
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
    kotlinOptions {
        jvmTarget = "17"
    }
}

dependencies {
    // API Xposed cũ, LSPosed hỗ trợ ngược — chỉ cần lúc biên dịch, không
    // đóng gói vào APK (module chạy nhờ framework LSPosed cung cấp sẵn).
    compileOnly("de.robv.android.xposed:api:82")
}
