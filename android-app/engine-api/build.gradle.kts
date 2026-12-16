plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.serialization)
}

android {
    namespace = "id.statforge.engine.api"
    compileSdk = providers.gradleProperty("statforge.compileSdk").get().toInt()
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
}

dependencies {
    implementation(libs.kotlinx.serialization.json)
    testImplementation(libs.junit)
}
