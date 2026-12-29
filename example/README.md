<!-- Modified by gpui-pocket (c-noblet/gpui-pocket). -->
# gpui-pocket example

One plain screen per system feature and per Package, with no component library. Every control has a role and a label and is at least 48 dp high, so that `uiautomator` can drive it. Android Back returns to the index.

`docs/checks.md` says what to do on each screen and what to see. `scripts/phone-check.sh` runs the steps that can be scripted.

## Run on Android

You need the Android SDK and NDK, `cargo-ndk`, and the `aarch64-linux-android` target.

```sh
./build.sh android
```

## Open one screen

```sh
adb shell am force-stop io.github.c_noblet.gpui_pocket.example
adb shell am start -n io.github.c_noblet.gpui_pocket.example/io.github.c_noblet.gpui_pocket.GpuiActivity \
  -a android.intent.action.VIEW -d gpui://text-input
```

The names are `text-input`, `lifecycle`, `links`, `accessibility`, `pickers`, `native-view`, then the name of each Package, such as `camera`.

## Run on iOS

```sh
./build.sh ios --simulator
```

You need Xcode, XcodeGen and the `aarch64-apple-ios-sim` target. To sign for a device, set `DEVELOPMENT_TEAM` to your Apple team id. CI only compiles iOS: nobody has run this example there.

## Code

| Path | What it holds |
|---|---|
| `src/lib.rs` | Entry points |
| `src/app.rs` | The root view: current screen, Back, Tab, insets |
| `src/ui.rs` | Controls and result lines |
| `src/calls.rs` | The screen made of one button per call |
| `src/screens/` | System features, and the list of every screen |
| `src/packages/` | One file per Package |
