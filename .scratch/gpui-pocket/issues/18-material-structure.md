# 18: Material structure and navigation are Ready

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** App bar, scaffold, navigation bar, drawer and rail, tabs, lists, cards, expansion tile, divider, tooltip, dialogs (basic, simple, full screen) and sheets are Ready.

**Blocked by:** 16

**Status:** ready-for-agent

- [ ] Each has a role, a label, a 48 dp target, a visible focus and keyboard use, and follows light and dark
- [ ] Colours come from the app
- [ ] Checked in the gallery with touch and TalkBack on a phone, then labelled Ready
- [ ] Back closes a dialog, a sheet, a menu or a drawer before it leaves the screen

## Answer (lot `structure`)

App bars, scaffold, navigation bar and rail, tabs, list tile, expansion tile, card and divider are rebuilt on branch `lot/structure` of gpui-pocket-ui, with host tests (138 pass). No criterion is ticked: each also needs the other lots' components or a phone. See `.scratch/pocket-ui-structure.md`.
