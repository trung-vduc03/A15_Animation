pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositories {
        google()
        mavenCentral()
        // Kho chứa de.robv.android.xposed:api — LSPosed tương thích ngược API Xposed cũ.
        maven("https://api.xposed.info")
    }
}

rootProject.name = "a15-anim-companion"
include(":app")
