# 08: Activity and file picker in Kotlin

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** The app starts, survives a recreation, reports insets and picks a file, through Kotlin classes that hold no logic.

**Blocked by:** 05, 07

**Status:** ready-for-agent

- [x] Apps need the Kotlin plugin: the example shows the smallest Android build
- [x] Each class states which Android requirement it answers
- [ ] Checked before and after on Android 8 and 11: cold start, recreation, HOME and back, night mode, file picker, Back
- [x] The size of the example's APK is given before and after

## Answer

`GpuiActivity`, `GpuiInputActivity`, `GpuiPathPicker` and `GpuiPickerActivity` are Kotlin; each KDoc names its Android requirement. `docs/android.md` gives the build an app needs; `example/android/gradle/app/build.gradle.kts` is the proof, built with Gradle in the builder image.

Example APK, debug, arm64: 494,270,653 bytes before, 495,285,671 after (dex +23 kB, native library +1.0 MB of unstripped debug code).

Not proven: nothing was run on a phone or an emulator. `GpuiPlatformView` stays Java, because ticket 10 moves its logic too.
