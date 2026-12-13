plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("com.google.gms.google-services")
}
val compactArm64 = providers.gradleProperty("compactArm64").orNull == "true"

androidComponents.onVariants(androidComponents.selector().withBuildType("release")) { variant ->
    // APK downloads include the offline OCR binaries, which compress well.
    variant.packaging.jniLibs.useLegacyPackaging.set(true)
}

android {
    namespace = "it.registrovoti.mobile"
    compileSdk = 35
    ndkVersion = "28.2.13676358"
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }
    defaultConfig {
        applicationId = "it.registrovoti.mobile"
        minSdk = 26
        targetSdk = 35
        if (compactArm64) {
            ndk { abiFilters += "arm64-v8a" }
        }
        versionCode = 33
        versionName = "3.0.8-rust-preview"
    }
    sourceSets.getByName("main").assets.setSrcDirs(emptyList<String>())
}

val core = rootProject.file("core")
val rustSources = fileTree(core) { include("Cargo.toml", "Cargo.lock", "src/**") }
val targets = mapOf(
    "arm64-v8a" to "aarch64-linux-android",
    "armeabi-v7a" to "armv7-linux-androideabi",
    "x86" to "i686-linux-android",
    "x86_64" to "x86_64-linux-android"
).filterKeys { !compactArm64 || it == "arm64-v8a" }
val ndkDirectory = androidComponents.sdkComponents.sdkDirectory.map { it.dir("ndk/${android.ndkVersion}") }
val api = android.defaultConfig.minSdk!!
val nativeLibraries = targets.mapValues { (abi, target) ->
    tasks.register<Exec>("cargoBuild" + abi.replace("-", "_")) {
        workingDir(core)
        inputs.files(rustSources)
        inputs.property("api", api)
        inputs.property("ndkVersion", android.ndkVersion)
        outputs.file(core.resolve("target/$target/release/libregistro_android.so"))
        environment("CARGO_TARGET_DIR", core.resolve("target"))
        doFirst {
            val clang = ndkDirectory.get().asFile.resolve("toolchains/llvm/prebuilt")
                .listFiles()?.singleOrNull { it.isDirectory }?.resolve("bin/clang")
                ?: error("Installa Android NDK ${android.ndkVersion} da SDK Manager.")
            val linker = if (clang.exists()) clang else File("$clang.exe")
            val triple = target.replace("armv7-", "armv7a-")
            commandLine("cargo", "rustc", "--locked", "--release", "--target", target, "--",
                "-C", "linker=$linker", "-C", "link-arg=--target=$triple$api")
        }
    }
}
val rustJniLibs = tasks.register<Sync>("rustJniLibs") {
    nativeLibraries.forEach { (abi, build) -> from(build) { into(abi) } }
    into(layout.buildDirectory.dir("generated/rustJniLibs"))
}
android.sourceSets.getByName("main").jniLibs.srcDir(layout.buildDirectory.dir("generated/rustJniLibs"))
tasks.configureEach {
    if (name.startsWith("merge") && name.endsWith("JniLibFolders")) dependsOn(rustJniLibs)
}

val cargoHost = tasks.register<Exec>("cargoBuildHost") {
    workingDir(core)
    environment("CARGO_TARGET_DIR", core.resolve("target"))
    commandLine("cargo", "build", "--locked")
}
tasks.withType<Test>().configureEach {
    dependsOn(cargoHost)
    inputs.files(rustSources)
    systemProperty("java.library.path", core.resolve("target/debug").absolutePath)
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
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("androidx.lifecycle:lifecycle-viewmodel-ktx:2.8.3")
    implementation("androidx.customview:customview:1.0.0")
    implementation(platform("com.google.firebase:firebase-bom:33.10.0"))
    implementation("com.google.firebase:firebase-auth")
    implementation("com.google.firebase:firebase-firestore")
    implementation("androidx.credentials:credentials:1.5.0")
    implementation("androidx.credentials:credentials-play-services-auth:1.5.0")
    implementation("com.google.android.libraries.identity.googleid:googleid:1.1.1")
}

kotlin { compilerOptions { jvmTarget.set(org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17) } }
