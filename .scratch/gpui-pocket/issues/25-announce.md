# 25: An app can speak through the screen reader

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Pocket lets an app say a short text through the screen reader without moving the focus, for a snackbar or an error.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] A live region is tried on a phone first: if the accessibility layer already announces it, no new call is added
- [ ] Nothing happens when no screen reader is on, or when no activity is attached
- [x] No new JVM class
- [ ] Checked with TalkBack on Android 8 and 11

## Answer

2026-12-29. `gpui_pocket::announce(text)` calls `View.announceForAccessibility` on the window's decor view (deprecated in Android 16). The live region was not tried on a phone first: from reading the vendored `accesskit_android` 0.7.5, it sets the live region on the node but sends content-changed events from the host view only, so it probably stays silent. The example's `accessibility` screen has a button for each, for the phone to decide; if the live region is heard, `announce` can go.

Seen on the Android 17 emulator, without TalkBack: an announcement event with the text, and a text change event from the live node. What TalkBack says, and Android 8 and 11, are not observed.
