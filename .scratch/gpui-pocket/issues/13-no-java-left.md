# 13: No Java of ours is left

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** The project holds Rust and a small amount of Kotlin, and CI keeps it so.

**Blocked by:** 09, 10, 11, 12

**Status:** ready-for-agent

- [x] The only Java is the vendored accessibility class
- [x] CI fails on a new Java file
- [ ] Lines of Kotlin are given per class, with the reason for each
- [ ] A review covers the whole conversion: correctness, security, standards, licence, design
- [ ] A full phone run passes on Android 8 and 11, and on an emulator with a recent Android

## Answer

First criterion only, with ticket 11: `git ls-files '*.java'` answers `vendor/accesskit_android/java/dev/accesskit/android/Delegate.java`.
