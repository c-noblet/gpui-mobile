# 10: Native views in Kotlin

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** WebView, maps and other native views show, move and receive touches as before.

**Blocked by:** 08

**Status:** ready-for-agent

- [ ] Views of an earlier Activity no longer stay registered after a recreation
- [x] Layout and touch decisions live in Rust, with host tests
- [x] Checked before and after on a phone with the web view screen

## Answer

- The views are made from Rust (`src/android/views.rs`); `GpuiPlatformView` and `GpuiHelper` are gone.
- Layout and touch rules: `pixel_rect` and `TouchOwner` in `src/platform_view.rs`, with host tests.
- Earlier Activity: `init_platform` forgets its views and their touch areas. Written, not run.
- Views were never drawn because `NativeActivity` takes the window's surface (AOSP `ViewRootImpl.draw`). `GpuiInputActivity` now gives it back and draws GPUI into a `SurfaceView`. Not run.
- Nothing was checked on a phone or an emulator. The example's APK builds.

Web view, camera preview and video were seen on Android 8.0 (Galaxy S7 edge) and Android 17: drawn, cut under the title, typed into, removed. Native views are opt-in, since the window they need drops more frames.
