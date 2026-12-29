# 16: One Material foundation

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Material has one theme, one way to build a Component and no duplicate, so that the next tickets apply the same rules.

**Blocked by:** 06

**Status:** ready-for-agent

- [ ] Duplicates (button and buttons, card and cards, fab and fabs, the three text fields) become one Component each
- [ ] An overlay shared by dialogs, sheets, drawers and menus: Back closes it, focus and TalkBack stay inside, focus returns where it was
- [ ] A press starts on release, so that scrolling over a Component does not trigger it
- [x] Theme, focus, touch target and accessibility role are shared, with host tests
- [ ] One Component is Ready from end to end and serves as the model
- [ ] The gallery can be driven by accessibility labels, so that a check can be scripted

## Answer

Steps 16.0 (moves) and 16.1 (legacy files, showcases, `hero_card`, `surface` deleted; one gallery file per page) are done in `gpui-pocket-ui`, commits `7f4ff0b` and `1b6087d`. No criterion is met yet: `text_input` and `text_field` still both exist, and only the gallery index has accessibility labels. 16.2 and the rest are open. See `.scratch/pocket-ui.md`.

