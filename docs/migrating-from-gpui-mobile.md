# Migrating an app from gpui-mobile

1. `Cargo.toml`: `gpui-mobile = { git = ".../c-noblet/gpui-mobile", ... }` becomes `gpui-pocket = { git = "https://github.com/c-noblet/gpui-pocket", ... }`. Regenerate `Cargo.lock`. No dependency in the graph may keep the old address: cargo would build two copies.
2. Features: no Package is on by default. List the ones the app uses, including each one it got from the old defaults. `clipboard` and `url_launcher` are always built.
3. Rust: `gpui_mobile` becomes `gpui_pocket`, including `extern crate`.
4. Java and Kotlin imports and manifests: `dev.gpui.mobile.` becomes `io.github.c_noblet.gpui_pocket.`. Class names are unchanged (`GpuiActivity`, `GpuiInputActivity`, `GpuiPathPicker`, `GpuiPickerActivity`, `GpuiPermissionActivity`, `GpuiAuthActivity`); items 11, 13 and 15 say which are gone since. Gone, in case an app's own code called them: `GpuiPathPicker.openFiles`, `GpuiPickerActivity.getPendingResult` and `clearPendingResult`.
5. Gradle: the app now compiles Kotlin. Add each source folder to both `java` and `kotlin` source sets, set JVM 17 and `minSdk` 26, and drop the folders of the Packages that have none left (`clipboard` has none) ([android.md](android.md)).
6. ProGuard/R8: `-keep class dev.gpui.mobile.** { *; }` must become `-keep class io.github.c_noblet.gpui_pocket.** { *; }`. Forgetting it breaks the release build only, at launch.
7. Build tooling: scripts that locate the Java sources by the package name `"gpui-mobile"`, update scripts, `allow-git` in `deny.toml`, licence notice templates.
8. Test scripts that start `dev.gpui.mobile.GpuiActivity` with `adb`: new class name.
9. Regenerate the licence notices.
10. Components: `gpui_mobile::components` is gone. Material, Glass and shared are in the gpui-pocket-ui crate. `components::platform_view_element` is now `gpui_pocket::platform_view_element`.
11. Manifest: `GpuiPathPicker` is now `GpuiRequestActivity` (not exported, translucent, same `configChanges`), and it is the class behind GPUI's file prompt.
12. A Package call that waits for the user returns an error on GPUI's thread and on the UI thread. It used to freeze the app there.
13. `permission_handler`: `GpuiPermissionActivity` and `GpuiPermissions` are gone; remove the former from the manifest, `GpuiRequestActivity` takes its place. A request waits, so call it off GPUI's thread. `Photos`, `Videos`, `Audio` and `MediaLibrary` ask for `READ_EXTERNAL_STORAGE` below Android 13; on 14 declare `READ_MEDIA_VISUAL_USER_SELECTED` too and expect `Limited`. `LocationWhenInUse` asks for fine and coarse together and answers `Limited` for a coarse grant alone.
14. `local_auth`: `GpuiLocalAuth` is gone and `GpuiAuthActivity` is Kotlin, under the same name. Add the Package folders to the `kotlin` source set too.
15. `file_selector` and `image_picker`: `GpuiFilePicker`, `GpuiImagePicker` and `GpuiPickerActivity` are gone; remove the last one from the manifest, `GpuiRequestActivity` takes its place. A picked file is now a copy in the cache, and `path` is its file path. `get_save_path` and `get_directory_path` still give a `content://` address, now readable after the call.
16. `calendar`: `GpuiCalendar` is gone. A missing permission is now an error (it was an empty list), and text with `|` or line breaks is no longer cut.
17. `contacts`: `GpuiContacts` is gone. Names, numbers and labels keep their `,` and `:`.
18. `notifications`: `GpuiNotifications` is gone. `show` is an error when notifications are off for the app (it answered `ok`).
19. `location`: `GpuiLocation` is gone, `GpuiLocationListener.kt` takes its place in the same folder. A missing permission is now an error (the last known position was `None`), and the current position must be asked off GPUI's thread.
20. Native views: `GpuiPlatformView` and `GpuiHelper` are gone; drop `src/packages/webview/java`. A gesture now stays with the native view or with GPUI from its first finger down to its last up. The web view's calls act on the view of their handle, and `user_agent` is applied.
21. An app that shows a native view (web view, camera preview, video, map, platform view) adds `<meta-data android:name="io.github.c_noblet.gpui_pocket.native_views" android:value="true" />` to its activity, which must be a `GpuiInputActivity` (or `GpuiActivity`): see [Native views](android.md#native-views). Without it, creating one is an error. With it, that activity must not call `window.takeSurface`.
22. `sensors`: readings are real on Android (they were always `None`) and take up to a second; call them off GPUI's thread.
23. `audio` and `video_player`: `GpuiAudio` and `GpuiVideoPlayer` are gone. A Java failure is now the call's error (it answered `ok`), and so are a disposed player and playing before a source. `content://` addresses load.
24. `microphone`: `GpuiMicrophone` is gone. The microphone is released when the app is paused: `stop_recording` returns what was recorded, and `start_recording` begins a new file. `set_background_recording(true)` keeps it, and the app then runs its own foreground service of type `microphone`.
25. `media_session`: `GpuiMediaSession` is gone and `androidx.media` is no longer needed. Declare `<receiver android:name="io.github.c_noblet.gpui_pocket.GpuiMediaReceiver" android:exported="false" />` for the notification buttons before Android 13. Calls without a session are errors.
26. `camera`: `GpuiCamera` is gone. The camera is released when the app is paused; call `start_preview` to open it again. A recording is stopped then, and `stop_video_recording` returns it. `take_picture` needs a running preview and no recording, and answers that the preview is not ready just after `start_preview`. Pictures are in the app's cache. A setting on a released camera, a flash or a lock the camera does not have, and recording twice are errors. Lock errors also need the preview.
27. `image_picker`: a picture from the camera now works on Android 8 and 9, and needs `<provider android:name="io.github.c_noblet.gpui_pocket.GpuiCaptureProvider" android:authorities="${applicationId}.gpui.capture" android:exported="false" android:grantUriPermissions="true" />` in the manifest, plus the Package's folder in `java` and `kotlin` source sets.
28. `keyboard_height()` answers on Android too (it was always 0). Padding that adds it to `WindowInsets::ime` now counts the keyboard twice.
29. With the setting of line 21, both system bars are see-through: a theme's `statusBarColor` and `navigationBarColor` do not show over GPUI.
30. `font_scale()` is new. Add `fontScale` to the `configChanges` of your activities, or a change of the system's text size restarts the app's UI.
31. Debug builds open no window on some old Mali drivers. Add `[profile.dev.package.wgpu-types]` with `debug-assertions = false` to your workspace's `Cargo.toml`: see [Debug builds on old Mali drivers](android.md#debug-builds-on-old-mali-drivers).
32. Below Android 11 the soft keyboard is now in `WindowInsets::ime` and no longer in `safe_area.bottom`, as on later versions. An app that padded with `safe_area` alone uses `effective()`. See [Soft keyboard](android.md#soft-keyboard).
33. A window now starts with the system's light or dark mode. An app that set the window's appearance after `open_window` because windows started light can drop that.
34. `camera`: `create_camera` and `start_preview` return `CameraError` instead of `String`. `?` still turns it into a `String`; code that reads the message as a `String` calls `to_string()`. The preview now stays upright when the screen is turned (it was drawn sideways in landscape on Android), and `preview_size` gives the shape to give its view.

Stored data does not change: preference files and keys, notification channels, cache files and custom schemes keep their names. Log tags are unchanged.

## Launcher icons

This concerns an app whose launcher activity is `dev.gpui.mobile.GpuiActivity` itself. Renaming it changes the launcher component: on a Galaxy S7 edge (Android 8.0, Samsung launcher) the update removed the home screen icon, and an alias added in a later update did not bring it back. An app that launches its own activity class is not affected.

The first migrated release must ship an `<activity-alias>` with the old name. With it the icon stayed and started the app on that phone; other launchers and versions have not been tried. The launcher intent filter moves from the activity to the alias (not on both, or the app gets two icons), and `android.app.lib_name` is on both, since it is read from the component that was started:

```xml
<activity
    android:name="io.github.c_noblet.gpui_pocket.GpuiActivity"
    android:exported="true">
    <meta-data android:name="android.app.lib_name" android:value="app" />
</activity>
<activity-alias
    android:name="dev.gpui.mobile.GpuiActivity"
    android:exported="true"
    android:targetActivity="io.github.c_noblet.gpui_pocket.GpuiActivity">
    <meta-data android:name="android.app.lib_name" android:value="app" />
    <intent-filter>
        <action android:name="android.intent.action.MAIN" />
        <category android:name="android.intent.category.LAUNCHER" />
    </intent-filter>
</activity-alias>
```

The activity keeps its other attributes; `app` stands for the app's library name.
