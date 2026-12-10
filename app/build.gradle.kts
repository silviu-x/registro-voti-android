plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("org.jetbrains.kotlin.plugin.compose")
    id("com.google.gms.google-services")
}
android {
    namespace = "it.registrovoti.mobile"
    compileSdk = 35
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    defaultConfig {
        applicationId = "it.registrovoti.mobile"
        minSdk = 26
        targetSdk = 35
        if (providers.gradleProperty("compactArm64").orNull == "true") {
            ndk { abiFilters += "arm64-v8a" }
        }
        versionCode = 32
        versionName = "3.0.7"
    }
    buildFeatures {
        compose = true
    }
    sourceSets.getByName("main").assets.setSrcDirs(emptyList<String>())
}
dependencies {
    constraints {
        implementation("com.google.protobuf:protobuf-javalite:3.25.5") {
            because("GHSA-735f-pc8j-v9w8")
        }
        implementation("com.google.guava:guava:33.7.2-android") {
            because("GHSA-xxph-c9ww-hj94")
        }
    }
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250107")
    implementation("com.google.mlkit:text-recognition:16.0.1")
    implementation("androidx.activity:activity-compose:1.10.1")
    implementation("androidx.compose.material3:material3:1.3.2")
    implementation(platform("com.google.firebase:firebase-bom:33.10.0"))
    implementation("com.google.firebase:firebase-auth")
    implementation("com.google.firebase:firebase-firestore")
    implementation("androidx.credentials:credentials:1.5.0")
    implementation("androidx.credentials:credentials-play-services-auth:1.5.0")
    implementation("com.google.android.libraries.identity.googleid:googleid:1.1.1")
}

kotlin { compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) } }
