# 19: Feedback and shared Components are Ready

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Progress, snackbar, avatars, badges, skeletons and stat cards are Ready.

**Blocked by:** 16, 25

**Status:** ready-for-agent

- [ ] Each has a role, a label, a 48 dp target, a visible focus and keyboard use, and follows light and dark
- [x] Colours come from the app
- [ ] Checked in the gallery with touch and TalkBack on a phone, then labelled Ready
- [ ] A snackbar and a progress change are announced by TalkBack without taking the focus

## Answer

Lot `feedback` (`lot/feedback` of gpui-pocket-ui): the components are rebuilt, report `.scratch/pocket-ui-feedback.md`. Colours: no literal colour is left, each reads `Theme`. Not proven: anything on a phone, and the announcement of a progress change.
