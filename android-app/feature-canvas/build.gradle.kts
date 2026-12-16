plugins {
    alias(libs.plugins.android.library)
    alias(libs.plugins.kotlin.android)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

android {
    namespace = "id.statforge.canvas"
    compileSdk = providers.gradleProperty("statforge.compileSdk").get().toInt()
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
    buildFeatures { compose = true }
}

dependencies {
    implementation(project(":core-designsystem"))
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.foundation)
    implementation(libs.androidx.compose.material3)
    implementation(libs.kotlinx.serialization.json)
}
