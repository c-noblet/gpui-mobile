# Android

## What an app's build needs

The classes Android requires ship as sources with the crate, in Kotlin and Java, and the
app compiles them from the checkout cargo uses (`cargo metadata` gives its path), so that
they match the native library. The app needs:

- **Kotlin.** AGP 9 compiles it itself; pin its version with
  `classpath("org.jetbrains.kotlin:kotlin-gradle-plugin:2.4.21")`, the one the example is
  built with. On AGP 8, apply `org.jetbrains.kotlin.android` (not tried here).
- **`minSdk` 26** or later.
- **JVM 17**: `sourceCompatibility` and `targetCompatibility` at `JavaVersion.VERSION_17`.
  Kotlin follows them.
- **R8 rules**, when a build is minified, since manifests, JNI and Rust name these classes
  and their members as strings:

```proguard
-keep class io.github.c_noblet.gpui_pocket.** { *; }
```

- **The source folders**, each in both source sets:

```kotlin
android {
    sourceSets {
        getByName("main") {
            for (folder in listOf("android/java")) {
                java.directories.add("<gpui-pocket checkout>/src/$folder")
                kotlin.directories.add("<gpui-pocket checkout>/src/$folder")
            }
        }
    }
}
```

## Custom Android hosts

Custom Android hosts should extend `io.github.c_noblet.gpui_pocket.GpuiInputActivity` instead of
`android.app.NativeActivity` to receive multistage IME composition through a
native `InputConnection`. Include `src/android/java` (see above) and retain the usual
`android.app.lib_name` metadata. For GPUI file prompts, also register the non-exported
`GpuiRequestActivity` as shown in the
example manifest. The picker imports documents into app cache before returning
filesystem paths; it does not require broad storage permissions.

## Permissions and pickers

`GpuiRequestActivity` receives what Android only answers to an Activity: the result of
the file prompt and of the picker Packages, and the answer to a permission request.
Register it, not exported, translucent, with the same `configChanges` as the launcher
activity. One request is open at a time.

A Package call that waits for the user (a permission request, a picker, biometrics, the
current location) returns an error on GPUI's thread and on the UI thread, where the
answer could never arrive. Call it from a thread of your own.

## Back

Android's Back reaches GPUI as the key `back`; when nothing takes it, the app is left.
With predictive Back (targetSdk 36 or later) the system sends no key event, so
`GpuiInputActivity` registers an `OnBackInvokedCallback` that feeds the same key. The
price is that the system's predictive animation is not shown. A host that does not extend
that class must opt out with `android:enableOnBackInvokedCallback="false"`.

## Accessibility (Android)

GPUI's accessibility tree is exposed to TalkBack and to UiAutomator (`uiautomator dump`,
Appium) through [`accesskit_android`](https://crates.io/crates/accesskit_android); there is
nothing to enable in Rust. The crate used is a patched copy of 0.7.5 in
`vendor/accesskit_android` (see its `MODIFICATIONS.md`). A GPUI element becomes a node only when it has an id and a role,
for example `div().id("pay").role(gpui::Role::Button).aria_label("Pay")`. The tree is built
only while an accessibility client is connected, so it costs nothing otherwise.

The activity must extend `io.github.c_noblet.gpui_pocket.GpuiInputActivity` (see above). It provides
`gpuiA11yHost()`, the view the adapter attaches to, and an `AccessibilityManager` state
listener that tells Rust when a client connects or the last one leaves. A host that does not
extend it needs the same two pieces; without them accessibility stays off and a warning is
logged.

## Source folders

All classes are in the `io.github.c_noblet.gpui_pocket` package, under a folder named
`java` whatever their language.

- `src/android/java/` holds the Kotlin classes of the core (`GpuiActivity`,
  `GpuiInputActivity`, `GpuiRequestActivity`).
- A package that needs a class of its own keeps it in `src/packages/<name>/java/`, in
  Kotlin or Java. An app adds the folder of each such package it enables, to both source
  sets. The others are all Rust.

Every app adds `src/android/java` if its activity is `GpuiActivity` or `GpuiInputActivity`.
The packages `permission_handler`, `file_selector` and `image_picker` need it too, and its
`GpuiRequestActivity` in the manifest. Native views (`webview`, `maps`, the camera
preview, the video) are made from Rust; the last two report their surfaces through the
classes of their Package's folder.

`camera`, `media_session`, `video_player` and `image_picker` have such a folder. The last
one also needs its `GpuiCaptureProvider` in the manifest, with the authority
`<application id>.gpui.capture`, not exported, `grantUriPermissions` on. `media_session`
needs its `GpuiMediaReceiver` there for the notification buttons before Android 13.

## Run the example

The example has one screen per system feature and per Package; `gpui://<name>` opens one at launch. See [example/README.md](../example/README.md) and [checks.md](checks.md).

### Prerequisites

- **Rust** 1.100+ (the official `gpui-macros` 0.3.0 uses `str::trim_prefix`, stable since 1.100.0)
- **iOS**: macOS + Xcode 15+, [XcodeGen](https://github.com/yonaskolb/XcodeGen) (`brew install xcodegen`)
- **Android**: Android SDK + NDK r25+, [cargo-ndk](https://github.com/nickelc/cargo-ndk) (`cargo install cargo-ndk`)

### Build & Run

```bash
cd example

# iOS
./build.sh ios --device        # or --simulator
./build.sh ios --device --release

# Android
./build.sh android --device    # or --emulator
./build.sh android --device --release
ANDROID_ABI=x86_64 ./build.sh android --emulator
```

### Manual Build

```bash
# iOS
rustup target add aarch64-apple-ios
cd example && cargo build --target aarch64-apple-ios
cd ios && xcodegen generate --spec project.yml
xcodebuild -project GpuiExample.xcodeproj -scheme GpuiExample build

# Android
rustup target add aarch64-linux-android
cd example
cargo ndk -t arm64-v8a -P 31 -o android/gradle/app/src/main/jniLibs build
cd android/gradle && ./gradlew assembleDebug
```
