<!-- Modified by gpui-pocket (c-noblet/gpui-pocket). -->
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

### Copying the sources before Gradle

When Gradle cannot be given a path that only cargo knows, in a build container for
example, a script finds the checkout and copies the sources, before each build so that
they keep matching the native library. From the app's crate, with `jq`:

```bash
set -euo pipefail
checkout=$(dirname "$(cargo metadata --format-version 1 --filter-platform aarch64-linux-android |
  jq -r '.packages[] | select(.name == "gpui-pocket") | .manifest_path')")
classes=android/app/gpui-pocket-classes
rm -rf "$classes" && mkdir -p "$classes"
cp -R "$checkout/src/android/java/." "$classes/"
# Each enabled Package that has a java folder.
for package in file_selector image_picker; do
  if [ -d "$checkout/src/packages/$package/java" ]; then
    cp -R "$checkout/src/packages/$package/java/." "$classes/"
  fi
done
```

Both source sets then name `gpui-pocket-classes` (`java.directories.add` and
`kotlin.directories.add`), and the folder stays out of Git.

### Debug builds on old Mali drivers

In a debug build, wgpu turns its debugging flags on, and the Vulkan driver of a Mali-T880 on Android 8.0 (Galaxy S7 edge) then loses the device while it compiles a shader: no window opens. It decides from the debug assertions of `wgpu-types`, so an app that runs debug builds on such phones turns them off for that crate alone, in the `Cargo.toml` at the root of its workspace (profiles of a library are ignored):

```toml
[profile.dev.package.wgpu-types]
debug-assertions = false
```

A custom profile that inherits from `dev` keeps this; one that inherits from `release` has no debug assertions already.

## Custom Android hosts

Custom Android hosts should extend `io.github.c_noblet.gpui_pocket.GpuiInputActivity` instead of
`android.app.NativeActivity` to receive multistage IME composition through a
native `InputConnection`. Include `src/android/java` (see above) and retain the usual
`android.app.lib_name` metadata. For GPUI file prompts, also register the non-exported
`GpuiRequestActivity` as shown in the
example manifest. The picker imports documents into app cache before returning
filesystem paths; it does not require broad storage permissions. That prompt, GPUI's
`prompt_for_paths`, has no size limit; `file_selector` takes one in
`OpenFileOptions::max_bytes`, checked against the declared size before any copy and
again while copying.

## Permissions and pickers

`GpuiRequestActivity` receives what Android only answers to an Activity: the result of
the file prompt and of the picker Packages, and the answer to a permission request.
Register it, not exported, translucent, with the same `configChanges` as the launcher
activity. One request is open at a time.

Android may kill the process while a picker is in front, and nothing that waits for the
picker survives that. `file_selector::save_file` is the exception: it keeps the bytes in
`noBackupFilesDir` first, and the restored request Activity loads the library named by
the launcher's `android.app.lib_name`, writes them, and leaves the outcome for
`take_recovered_saves`. A host with no such meta-data loses the save. For the other
waiting calls, `take_lost_request` says that one was lost.

A Package call that waits for the user (a permission request, a picker, biometrics, the
current location) returns an error on GPUI's thread and on the UI thread, where the
answer could never arrive. Call it from a thread of your own.

## Soft keyboard

`WindowInsets::ime.bottom` is what the keyboard covers from the bottom of the window,
the navigation bar under it included, and `safe_area.bottom` is that of the bars, which
the keyboard does not move. Pad with `effective()`, which takes the larger.
`keyboard_height()` is the same number as `ime.bottom`.

Below Android 11 the keyboard has no inset of its own: Pocket calls it a keyboard when
the system window inset is larger than the stable one. The Activity must ask for
`android:windowSoftInputMode="adjustResize"` there, or Android reports nothing and both
numbers stay as without a keyboard. A window with `FLAG_FULLSCREEN` is known to get no
resize on those versions either; this has not been tried here.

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

### Long press and custom actions

`gpui_pocket::a11y_actions` declares a labelled long press and custom actions on an
element. TalkBack reads "double-tap and hold to <label>" for the first and lists the
others in its actions menu. A node built by hand does the same with
`on_a11y_action(Action::ShowContextMenu, ..)`, `Action::CustomAction` and
`a11y_synthetic_children`, with ids from 0 to `MAX_CUSTOM_ACTION_ID`; the entry with
`LONG_PRESS_LABEL_ID` names the long press. On iOS `accesskit_ios` 0.1.2 exposes
neither.

## Calling Java from an app

`gpui_pocket::android::java` is what the Packages call Android with. `call` runs a closure
with the Activity and `with_application` with the application context; a Java exception
is cleared and returned as the error. `application_context`, `cache_dir` and `load_class`
are there for the closure. Add `jni = "0.22"`, the version these signatures name, to the
app's Android dependencies. See the module's documentation for an example.

In a background job use `with_application`: the Activity that `call` and
`gpui_pocket::android::jni::activity` give may be gone. The context is kept from the first
Activity GPUI ran in, so a process started for a service or a receiver alone gets an error.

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
preview, the video) are made from Rust and need [a setting](#native-views); the last two report their surfaces through the
classes of their Package's folder.

`camera`, `media_session`, `video_player` and `image_picker` have such a folder. The last
one also needs its `GpuiCaptureProvider` in the manifest, with the authority
`<application id>.gpui.capture`, not exported, `grantUriPermissions` on. `media_session`
needs its `GpuiMediaReceiver` there for the notification buttons before Android 13.

## Native views

A `NativeActivity` takes the window's surface, and Android then draws none of the window's views. An app that shows a native view (platform view, web view, camera preview, video surface, map) asks Pocket to give the window back and draw GPUI into a `SurfaceView` behind it, with a `<meta-data>` on its activity:

```xml
<meta-data
    android:name="io.github.c_noblet.gpui_pocket.native_views"
    android:value="true" />
```

It is off by default: the `SurfaceView` cost some late frames and about 45 ms of cold start on a Galaxy S7 edge (Android 8.0). While it is off, creating a native view returns an error that names the setting. An activity extending `GpuiInputActivity` with the setting on must not call `window.takeSurface`. A plain `NativeActivity` that is not a `GpuiInputActivity` cannot show native views. The embedded mode, where the host app owns its Activity and window, needs no setting.

On, the system bars are made see-through: a theme's `statusBarColor` and `navigationBarColor` do not show over GPUI.

## Speaking through the screen reader

`gpui_pocket::announce(text)` has TalkBack say a text without moving its focus. It does nothing without a screen reader or an Activity, and nothing on iOS. It uses `View.announceForAccessibility`, deprecated in Android 16.

GPUI has no live region builder; an element can set one with `a11y_synthetic_children(|tree| tree.parent_node().set_live(Live::Polite))`. From reading the vendored `accesskit_android` 0.7.5, this probably stays silent: it marks the node as a live region but sends content-changed events from the host view only, never from that node. The example's `accessibility` screen has one button for each, to decide on a phone.

## Font size

`gpui_pocket::font_scale()` is the text size the person chose in the system settings, 1.0 by default, and `set_font_scale_callback` says when it changes while the app runs; the window is redrawn after a change. It is `Configuration.fontScale` itself, up to 2.0 on Android 14 and later. Android 14 applies it to `sp` non-linearly (large text grows less); a single factor applied to GPUI's rem is linear. Pocket does not resize anything by itself. On iOS it is always 1.0.

Add `fontScale` to the `configChanges` of the launcher Activity (and of `GpuiRequestActivity`). Without it Android recreates the Activity on a change and the app starts over.

## A device without usable graphics

When the first window cannot open for want of a graphics adapter, Pocket logs the reason, shows a toast ("This app cannot start: no usable graphics on this device.") and finishes the Activity. In the embedded mode it only logs: the host app owns its Activity.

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
