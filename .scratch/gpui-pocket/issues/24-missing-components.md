# 24: The Components that were missing

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** An app finds in Pocket UI every common Component of a phone interface, not only those inherited from the Origin Project.

**Blocked by:** 17, 18, 19

**Blocks:** 23

**Status:** ready-for-agent

- [ ] The list is closed before the work starts. It compares the inherited Components with the Material 3 catalogue, with the mobile parts of other GPUI libraries, and with what the owner's apps built by hand
- [ ] At least examined: date picker, time picker, select and autocomplete, pull to refresh, swipe actions on a row, reorderable list, long lists drawn on demand, carousel, pager with dots, split button and button group, FAB menu, toolbar, banner, empty state, stepper, code entry field, rating, simple data table, image with loading and error states
- [ ] Options dropped by the rebuild come back: error state of the checkbox, icons in the switch, elevated chips, tick marks and value label of the slider
- [ ] The bottom sheet follows the finger and can be partly open, the drawer closes with a swipe, a menu takes section headers and submenus
- [ ] What is left out is written down with the reason
- [ ] Each one follows the model of ticket 16: role, label, 48 dp target, visible focus and keyboard use, light and dark, colours from the app
- [ ] A gesture (swipe, reorder, pull) always has another way that TalkBack and a keyboard can use
- [ ] Checked in the gallery with touch and TalkBack on a phone, then labelled Ready
