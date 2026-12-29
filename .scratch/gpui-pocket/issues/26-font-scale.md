# 26: The text size of the phone reaches the app

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** A person who asked Android for larger text gets larger text in an app built on Pocket.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] Pocket gives the system font scale, and says when it changes while the app runs
- [x] No new JVM class, or the reason for one
- [x] Pocket UI applies it in one place, through the size of the rem, and an app can opt out
- [ ] Checked at the largest setting on a phone: Pocket's example and the gallery stay readable

## Answer

2026-12-29. `gpui_pocket::font_scale()` and `set_font_scale_callback`, from `Configuration.fontScale`; on Android 14+ this is the setting itself, not the non-linear `sp` conversion. 1.0 on iOS. The app adds `fontScale` to `configChanges`, else a change recreates the Activity.

Proof: on the Android 17 emulator the example showed 1.00, 1.30, 2.00 and 1.00 as the setting changed, with its counter and entry point run kept. The callback's rule has a host test. Pocket UI does not apply the scale yet, and no phone was tried.

2026-12-29, Pocket UI (branch lot/options): OverlayHost multiplies the rem by the scale, ignore_system_font_scale opts out; host test with an injected scale. The gallery manifest lists fontScale. No phone.
