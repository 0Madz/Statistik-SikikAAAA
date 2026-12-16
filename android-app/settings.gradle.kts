pluginManagement {
    repositories {
        google()
        mavenCentral()
        gradlePluginPortal()
    }
}

dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories {
        google()
        mavenCentral()
    }
}

rootProject.name = "StatForge"
include(":app", ":engine-api", ":core-common", ":core-designsystem", ":feature-data-studio", ":feature-output", ":feature-canvas")

// AGEN-2 owns the public API; the implementation belongs to PLATFORM.
if (file("engine-bridge/build.gradle.kts").exists()) {
    include(":engine-bridge")
}
