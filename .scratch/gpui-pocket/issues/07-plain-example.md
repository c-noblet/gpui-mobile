# 07: Pocket's example is plain and without gpui-kit

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** One plain screen per system feature and per Package. The chat and Markdown screens based on gpui-kit are gone.

**Blocked by:** 06

**Status:** ready-for-agent

- [x] Neither repository depends on gpui-kit
- [x] Every Package has a screen, except those that cannot be shown, which are listed
- [x] Each screen can be driven by touch and by accessibility labels, so that a check can be scripted
- [x] The steps to check each Package are written: they serve as the before and after of tickets 08 to 13

## Answer

Branch `pocket/example`.

- gpui-kit: absent from `Cargo.toml` and `example/Cargo.toml` here, and from the two manifests of gpui-pocket-ui (grep).
- Screens: all 30 Packages have one in `example/src/packages/`, so the list of those that cannot be shown is empty. `docs/checks.md` ends with the parts a screen cannot show.
- Steps: `docs/checks.md`. Its expected results come from reading the code and still have to be confirmed on a first run.
- Driven by touch and labels: not proven, the example was never launched (no phone, no Android SDK or AVD). `scripts/phone-check.sh` passes shellcheck and ran to the end against a fake `adb` only.
- Built: clippy `-D warnings` for host, aarch64-linux-android and both iOS targets (C compilers stubbed), debug APK through Gradle.

Branch `pocket/emulator`, 2026-12-29, Android 17 emulator: the two points left open above are settled.

- Driven by touch and labels: `scripts/phone-check.sh` passed 73 checks with 0 failures, and the other checks were driven on the same labels through `uiautomator` and `input`.
- Steps: the expected results of `docs/checks.md` now state what was observed. Package defects are in `.scratch/gpui-pocket/package-defects.md`.
