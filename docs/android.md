# Android

## Custom Android hosts

Custom Android hosts should extend `io.github.c_noblet.gpui_pocket.GpuiInputActivity` instead of
`android.app.NativeActivity` to receive multistage IME composition through a
native `InputConnection`. Include `GpuiInputActivity.java` and retain the usual
`android.app.lib_name` metadata. For GPUI file prompts, also package
`GpuiPathPicker.java` and register its non-exported Activity as shown in the
example manifest. The picker imports documents into app cache before returning
filesystem paths; it does not require broad storage permissions.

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

## Android Java sources

Several packages call into small Java helper classes in the `io.github.c_noblet.gpui_pocket`
package. They ship with the crate:

- Each package keeps its own helpers in `src/packages/<name>/java/`, for
  example `src/packages/clipboard/java/io/github/c_noblet/gpui_pocket/GpuiClipboard.java`.
- Classes used by the core or by more than one package (`GpuiActivity`,
  `GpuiInputActivity`, `GpuiPathPicker`, `GpuiPickerActivity`,
  `GpuiPlatformView`) are in `src/android/java/`.

An app adds the `java` folder of each package it enables to its Gradle source
set.

It also adds `src/android/java` when it uses the shared classes. These
packages need it: `file_selector` and `image_picker` (for
`GpuiPickerActivity`), and `camera`, `video_player`, `webview` and `maps`
(their views are created by `GpuiPlatformView`). So does any app that uses
`GpuiActivity` as its activity.

`src/android/java` compiles on its own. It finds `GpuiMediaSession`,
`GpuiVideoPlayer` and `GpuiCamera` by name at runtime, so the `media_session`,
`video_player` and `camera` folders are needed only when the app uses that
package.

Every app also adds `src/packages/clipboard/java`, since the clipboard is always built. Without it, copy and paste only work inside the app.

For example:

```kotlin
android {
    sourceSets {
        getByName("main") {
            java.directories.add("<path to gpui-pocket>/src/packages/clipboard/java")
        }
    }
}
```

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
