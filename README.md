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

The example app has not been launched since it was rewritten.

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

`clipboard` and `url_launcher` are always built, because GPUI's clipboard and `open_url` use them on Android.

| Package | State | Proof |
|---|---|---|
| `audio` | Unverified | none |
| `battery` | Unverified | none |
| `calendar` | Unverified | none |
| `camera` | Unverified | none |
| `clipboard` | Unverified | none |
| `connectivity` | Unverified | none |
| `contacts` | Unverified | none |
| `deeplink` | Unverified | none |
| `device_info` | Unverified | none |
| `file_selector` | Unverified | none |
| `image_picker` | Unverified | none |
| `in_app_review` | Unverified | none |
| `local_auth` | Unverified | none |
| `location` | Unverified | none |
| `maps` | Unverified | none |
| `maps_launcher` | Unverified | none |
| `media_session` (Android only) | Unverified | none |
| `microphone` | Unverified | none |
| `network_info` | Unverified | none |
| `notifications` | Unverified | none |
| `package_info` | Unverified | none |
| `path_provider` | Unverified | none |
| `permission_handler` | Unverified | none |
| `sensors` | Unverified | none |
| `share` | Unverified | none |
| `shared_preferences` | Unverified | none |
| `url_launcher` | Unverified | none |
| `vibration` | Unverified | none |
| `video_player` | Unverified | none |
| `webview` | Unverified | none |

## Credits

gpui-mobile was written by Balamurali Pandranki and its contributors, and some fixes here are adapted from longbridge's copy of it. [NOTICE](NOTICE) names them. Changes to the Origin Project are read about once a month: [docs/origin-watch.md](docs/origin-watch.md).

## License

[Apache-2.0](LICENSE-APACHE). The vendored AccessKit adapter in `vendor/accesskit_android` keeps its own licences.
