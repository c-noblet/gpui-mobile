// Modified by gpui-pocket (c-noblet/gpui-pocket).
// App module build.gradle.kts for the GPUI Pocket Android Example.
//
// This module packages the pre-compiled Rust native library into an APK
// that uses Android's NativeActivity to host the GPUI application.
//
// The Rust library must be compiled separately and placed into
// app/src/main/jniLibs/<abi>/ before building the APK.
//
// Quick start:
//   cd <repo-root>
//   cargo ndk -t arm64-v8a -o example/android_app/gradle/app/src/main/jniLibs \
//       build --example android_app --release
//   cd example/android_app/gradle
//   ./gradlew assembleDebug

plugins {
    id("com.android.application")
}

android {
    namespace = "io.github.c_noblet.gpui_pocket.example"
    compileSdk = 37

    defaultConfig {
        applicationId = "io.github.c_noblet.gpui_pocket.example"
        minSdk = 26          // Vulkan 1.0 is mandatory from API 26+
        targetSdk = 37
        versionCode = 1
        versionName = "1.0.0"

        // Tell NativeActivity which .so to load.
        // This must match the cdylib / example output name.
        // `-Pabi=x86_64` packs the library of an emulator instead.
        ndk {
            abiFilters += ((project.findProperty("abi") as String?) ?: "arm64-v8a").split(",")
        }

        // Forward the library name to the manifest via a placeholder.
        manifestPlaceholders["nativeLibraryName"] = "gpui_pocket_example"
    }

    buildTypes {
        release {
            isMinifyEnabled = false
            proguardFiles(
                getDefaultProguardFile("proguard-android-optimize.txt"),
                "proguard-rules.pro"
            )
        }
        debug {
            isDebuggable = true
            isJniDebuggable = true
        }
    }

    // We do NOT use CMake / ndk-build — the native library is compiled
    // externally via cargo-ndk and placed directly into jniLibs.
    //
    // Disable the built-in native build system so Gradle doesn't look for
    // a CMakeLists.txt or Android.mk.
    externalNativeBuild {
        // Intentionally left empty.
    }

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    // Tell Gradle where the pre-built .so files live, and compile the Kotlin and
    // Java classes shipped with the crate (src/android/java and every
    // src/packages/<name>/java folder) instead of keeping copies here.
    // New packages with a java/ folder are picked up automatically.
    // AGP 9 compiles Kotlin itself; Kotlin files need the `kotlin` source set.
    sourceSets {
        getByName("main") {
            jniLibs.srcDirs("src/main/jniLibs")

            // The module directory is <repo>/example/android/gradle/app.
            val crateSrc = file("../../../../src")
            java.srcDir(File(crateSrc, "android/java"))
            kotlin.srcDir(File(crateSrc, "android/java"))
            File(crateSrc, "packages")
                .listFiles { dir -> File(dir, "java").isDirectory }
                ?.sortedBy { it.name }
                ?.forEach {
                    java.srcDir(File(it, "java"))
                    kotlin.srcDir(File(it, "java"))
                }
        }
    }

    packaging {
        // Prevent stripping of the Rust library — cargo already strips in
        // release mode and stripping again can break backtraces.
        jniLibs {
            // cargo-ndk also copies the dependency's own cdylib, which nothing loads.
            excludes += "**/libgpui_pocket.so"
            keepDebugSymbols += listOf(
                "*/arm64-v8a/libgpui_pocket_example.so",
                "*/armeabi-v7a/libgpui_pocket_example.so",
                "*/x86_64/libgpui_pocket_example.so",
                "*/x86/libgpui_pocket_example.so"
            )
        }
    }

    // Lint configuration — relaxed for an example project.
    lint {
        abortOnError = false
        checkReleaseBuilds = false
    }
}

dependencies {
    // AndroidX core for NotificationCompat (used by GpuiNotifications)
    implementation("androidx.core:core:1.12.0")
    // AndroidX SplashScreen compat (used by GpuiActivity to hold splash until native init)
    implementation("androidx.core:core-splashscreen:1.0.1")
    // AndroidX Biometric for BiometricPrompt (used by GpuiAuthActivity)
    implementation("androidx.biometric:biometric:1.1.0")
    // AndroidX Media for MediaSessionCompat (used by GpuiMediaSession for system controls)
    implementation("androidx.media:media:1.7.1")
}
