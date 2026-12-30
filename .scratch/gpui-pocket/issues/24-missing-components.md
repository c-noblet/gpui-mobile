# 24: The Components that were missing

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** An app finds in Pocket UI every common Component of a phone interface, not only those inherited from the Origin Project.

**Blocked by:** 17, 18, 19

**Blocks:** 23

**Status:** ready-for-agent

- [x] The list is closed before the work starts. It compares the inherited Components with the Material 3 catalogue, with the mobile parts of other GPUI libraries, and with what the owner's apps built by hand
- [x] At least examined: date picker, time picker, select and autocomplete, pull to refresh, swipe actions on a row, reorderable list, long lists drawn on demand, carousel, pager with dots, split button and button group, FAB menu, toolbar, banner, empty state, stepper, code entry field, rating, simple data table, image with loading and error states
- [x] Options dropped by the rebuild come back: error state of the checkbox, icons in the switch, elevated chips, tick marks and value label of the slider
- [x] The bottom sheet follows the finger and can be partly open, the drawer closes with a swipe, a menu takes section headers and submenus
- [ ] What is left out is written down with the reason
- [ ] Each one follows the model of ticket 16: role, label, 48 dp target, visible focus and keyboard use, light and dark, colours from the app
- [ ] A gesture (swipe, reorder, pull) always has another way that TalkBack and a keyboard can use
- [ ] Checked in the gallery with touch and TalkBack on a phone, then labelled Ready

## Answer (options lot)

2026-12-29, branch lot/options of gpui-pocket-ui. Dropped options, partial and following bottom sheet, drawer swipe, menu headers and submenus: host tests only, no phone.

The owner chose the whole list for 0.1 on 29 December 2026.

## Answer (content lot)

2026-12-29, branch lot/content of gpui-pocket-ui. Long list with pull to refresh, swipe row, reorderable list, data table, banner (a card), empty and error state, image, carousel, pager: host tests and off-screen pictures, no phone. Details and what was left out: `.scratch/pocket-ui-content.md`.

## Answer (input lot)

2026-12-29, branch lot/input of gpui-pocket-ui. Select, autocomplete, number stepper, date picker, time input, code entry, rating, flow stepper, button group and split button, FAB menu, toolbar: host tests and off-screen pictures, no phone. With the content lot, every name of the "at least examined" line has a Component or a documented use of one. Left out: the clock dial of the time picker; a connected button group is the existing segmented button. Details: `.scratch/pocket-ui-input.md`.

## Answer (gallery on devices)

2026-12-30. On the Galaxy S7 edge (Android 8.0), with a build from before the fixes below: every page opens without a crash, the gestures and the overlays work by touch, and 16 kinds of control answer a TalkBack double tap. Speech was not heard.

Found there and fixed since, checked on an Android 17 emulator only: Tab inside a text field, a field hidden by the keyboard (new `ScrollPage`), hours and minutes of the time input, words cut in tabs and segments at the largest text, the badge over a navigation icon, a read-only field that showed its end. A vertical swipe from a slider's handle, also fixed, has a host test only. Tabs now carry a role description, not confirmed with TalkBack.

Left before Ready: check these fixes on the phone, and listen to TalkBack.
