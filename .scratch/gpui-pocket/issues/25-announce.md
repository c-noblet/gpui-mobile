# 25: An app can speak through the screen reader

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Pocket lets an app say a short text through the screen reader without moving the focus, for a snackbar or an error.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] A live region is tried on a phone first: if the accessibility layer already announces it, no new call is added
- [ ] Nothing happens when no screen reader is on, or when no activity is attached
- [ ] No new JVM class
- [ ] Checked with TalkBack on Android 8 and 11
