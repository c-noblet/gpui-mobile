<!-- Modified by gpui-pocket (c-noblet/gpui-pocket). -->

# gpui-pocket

The Android and iOS platform layer for [GPUI](https://github.com/zed-industries/zed) 0.3.0: window, rendering, touch, keyboard, lifecycle, accessibility, and optional Packages for phone features. It is an independent project made from [gpui-mobile](https://github.com/itsbalamurali/gpui-mobile).

It serves its owner's apps. They prove it and adapt to it.

It has no component: Material, Glass and shared widgets live in gpui-pocket-ui, which depends on this crate. The element that places a native view stays here, as `gpui_pocket::platform_view_element`.

## State

Before 0.1. No promise of a stable API or of support. Issues and pull requests are closed to others, nothing is published on crates.io, and security problems can be [reported in private](SECURITY.md).

Version 0.1 is a Git tag on gpui-pocket and on gpui-pocket-ui. It comes when:

- the examples pass on Android 8, Android 11 and a recent version (emulator);
- no Java of ours is left;
- four of the owner's apps have migrated and confirmed the API.

## Platforms

| Platform | What was tried |
|---|---|
| Android 8.0, arm64 | Galaxy S7 edge, Samsung keyboard, December 2026, through three of the owner's apps: launch, typing, Back, Activity recreation, leaving and coming back. Those builds predate the rename. |
| Other Android versions | Not tried on a phone. The minimum is API 26. |
| iOS (experimental) | CI compiles it. Nobody tests it on a device, and it gains nothing until an app needs it. |

The rewritten example app, without Java, has run on an Android 17 emulator, not yet on a phone.

## Example

[`example/`](example/README.md) has one plain screen per system feature and per Package. [docs/checks.md](docs/checks.md) says what to check on each, and `scripts/phone-check.sh` runs what can be scripted.

## Use it from an app

```toml
[dependencies]
gpui-pocket = { git = "https://github.com/c-noblet/gpui-pocket", branch = "main", features = ["camera"] }
```

`Cargo.lock` pins the commit, and `main` is never rewritten. You need Rust 1.100 or later. No Package is on by default. An Android app also compiles some Kotlin and Java sources from the checkout: see [docs/android.md](docs/android.md).

Coming from gpui-mobile: [docs/migrating-from-gpui-mobile.md](docs/migrating-from-gpui-mobile.md).

## Packages

A Package is Verified when an app or the example proved it on a real phone, with the Android version and the date. None has such a proof yet.

The Android code of most Packages was rewritten in Rust. The scripted checks passed on that code on the emulator; a row that says more was also tried by hand.

`clipboard` and `url_launcher` are always built, because GPUI's clipboard and `open_url` use them on Android.

| Package | State | Proof |
|---|---|---|
| `audio` | Unverified | emulator, Android 17, 2026-12-29: every call answers, rewritten code; sound not heard |
| `battery` | Unverified | emulator, Android 17, 2026-12-29: level and state, rewritten code |
| `calendar` | Unverified | emulator, Android 17, 2026-12-29: made-up calendar: list, create, read, delete |
| `camera` | Unverified | emulator, Android 17, 2026-12-29: preview shown, picture, video, zoom, front camera, released on HOME and reopened; no flash to try; 2026-12-31: preview frames in memory, landscape, refused permission, also seen on a Galaxy S7 edge, Android 8.0; iOS only compiled; its view needs [`native_views`](docs/android.md#native-views) |
| `clipboard` | Unverified | emulator, Android 17, 2026-12-29: set, get, has, rewritten code |
| `connectivity` | Unverified | emulator, Android 17, 2026-12-29: answers |
| `contacts` | Unverified | emulator, Android 17, 2026-12-29: list, made-up contact, rewritten code |
| `deeplink` | Unverified | emulator, Android 17, 2026-12-29: launch link and new links counted, rewritten code |
| `device_info` | Unverified | emulator, Android 17, 2026-12-29: right values, not physical |
| `file_selector` | Unverified | emulator, Android 17, 2026-12-29: picks answer; a picked video is readable, rewritten code |
| `image_picker` | Unverified | emulator, Android 17, 2026-12-29: camera picture answers a file, rewritten code; gallery seen before the rewrite |
| `in_app_review` | Unverified | emulator, Android 17, 2026-12-29: available, both open the store page |
| `local_auth` | Unverified | emulator, Android 17, 2026-12-29: fingerprint success and cancel |
| `location` | Unverified | emulator, Android 17, 2026-12-29: simulated position, distance, bearing, service off |
| `maps` | Unverified | emulator, Android 17, 2026-12-29: calls answer; nothing is drawn (fix not run); its view needs [`native_views`](docs/android.md#native-views) |
| `maps_launcher` | Unverified | emulator, Android 17, 2026-12-29: all three open Maps |
| `media_session` (Android only) | Unverified | emulator, Android 17, 2026-12-29: init, metadata, state; a headset pause key reaches the app; notification buttons not tried |
| `microphone` | Unverified | emulator, Android 17, 2026-12-29: records, released on HOME, Stop returns the recording |
| `network_info` | Unverified | emulator, Android 17, 2026-12-29: address on Wi-Fi, none without |
| `notifications` | Unverified | emulator, Android 17, 2026-12-29: shown, cancelled, refused is an error |
| `package_info` | Unverified | emulator, Android 17, 2026-12-29: right values |
| `path_provider` | Unverified | emulator, Android 17, 2026-12-29: four paths |
| `permission_handler` | Unverified | emulator, Android 17, 2026-12-29: request, refuse twice gives PermanentlyDenied, check |
| `sensors` | Unverified | emulator, Android 17, 2026-12-29: accelerometer, gyroscope, magnetometer and barometer read values |
| `share` | Unverified | emulator, Android 17, 2026-12-29: the sheet opens with text, title and address |
| `shared_preferences` | Unverified | emulator, Android 17, 2026-12-29: write, read after restart, remove |
| `url_launcher` | Unverified | emulator, Android 17, 2026-12-29: can-launch answers, browser opens |
| `vibration` | Unverified | emulator, Android 17, 2026-12-29: system log shows each request; nothing felt |
| `video_player` | Unverified | emulator, Android 17, 2026-12-29: picked video loads by path and address, surface shows and hides, dispose; its view needs [`native_views`](docs/android.md#native-views) |
| `webview` | Unverified | emulator, Android 17, 2026-12-29: page drawn, script, typing, reload, dismiss, Back; its view needs [`native_views`](docs/android.md#native-views) |

## Credits

gpui-mobile was written by Balamurali Pandranki and its contributors, and some fixes here are adapted from longbridge's copy of it. [NOTICE](NOTICE) names them. Changes to the Origin Project are read about once a month: [docs/origin-watch.md](docs/origin-watch.md).

## License

[Apache-2.0](LICENSE-APACHE). The vendored AccessKit adapter in `vendor/accesskit_android` keeps its own licences.
