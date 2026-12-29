# Package defects

Seen on the Android 17 emulator (API 37, x86_64) on 2026-12-29 unless marked otherwise. A later run the same day, after the conversions, saw the fixes of the camera, microphone, media session, video player, native views, web view, sensors, notifications and `keyboard_height()` work on the emulator. They wait for tickets 10 to 12: a conversion keeps the behaviour or changes it in its own commit. `docs/checks.md` says how to see each.

## The five read from the code before

| # | Package | Defect | Reproduced |
|---|---|---|---|
| 1 | `webview` | `evaluate_javascript`, `go_back`, `reload`, `stop_loading` act on a WebView the Rust side never creates | No: nothing is visible to judge by |
| 2 | `media_session` | `init` fails off the UI thread. A session is still registered and takes metadata, but has no callback, so media keys are lost | Yes. Fixed by the rewrite; not run on a device |
| 3 | `deeplink` | `get_latest_link` is not updated by `onNewIntent` | Yes |
| 4 | several | JNI paths return `Err` without `exception_clear` | Fixed in `with_env` |
| 5 | `camera`, `image_picker`, `sensors` | Take picture fails (`Failed to capture photo`, null capture session), video records; the camera picker answers cancelled after a shot; readings are `None` | Yes. All three fixed; not run on a device |

## Found by running

| Area | Defect | Ticket |
|---|---|---|
| Native views (`native-view`, `webview`, camera preview, `maps`) | Views are laid out and receive touches but are never drawn. Cause, read in AOSP (`ViewRootImpl.draw`): `NativeActivity` takes the window's surface, so the window draws no view. Fix in `GpuiInputActivity`, not run on a device | 10 |
| `file_selector`, `image_picker` | The returned `content://` address cannot be read afterwards (`SecurityException`): the grant ends with the picker's Activity. Fixed by copying during the grant; not run on a device | 12 |
| `video_player` | `dispose` with a surface shown touches views off the main thread (`CalledFromWrongThreadException`) Fixed; not run on a device | 11 |
| `microphone` | Recording goes on after HOME Fixed; not run on a device | 11 |
| `camera` | The camera stays open after HOME Fixed; not run on a device | 11 |
| `lib.rs` | `keyboard_height()` is fed on iOS only, 0 on Android. Fixed | 09 |
| `GpuiInputActivity` | Once the window draws views, both system bars were painted black over GPUI. Fixed | 10 |
| accessibility | A text change from or to an empty text aborted a debug build while TalkBack or `uiautomator` listened. Fixed in the vendored adapter | 13 |
| native views | Were not clipped by GPUI: a scrolled camera preview covered the header. Now clipped to the element's content mask (camera, video, web view seen on the emulator). GPUI content still cannot be drawn above a native view, and iOS does not clip | 10 |
| scrolling | On the software emulator, frames take 98 ms with GPUI in a `SurfaceView` against 75 ms without. Not measured on a phone | 10 |
| `notifications` | Without POST_NOTIFICATIONS, `show` answers `ok` and nothing appears. Fixed: it is an error; not run on a device | 12 |

## Not a Package

| Defect | Where seen |
|---|---|
| Without Vulkan the window never opens (`create_window_surface: BadAlloc`, "already connected"), then "not responding" on the first touch. The failure is inside `gpui_renderer_wgpu` 0.3.0 | API 26 emulator image, OpenGL ES 3.0 only |
| Logcat warns `sending message to a Handler on a dead thread` (`IllegalStateException`); no visible effect, not investigated | Android 17 emulator |
