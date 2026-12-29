# 04: Caddie follows main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** Caddie leaves the origin project for the Main Line. It gets the keyboard and activity fixes, Back works, and `just gpui-update` performs a Fork Update.

**Blocked by:** 01, and the merge of Caddie's `feat/icons-ux` branch into its main

**Status:** resolved

- [x] The fork is a git dependency with `branch = "main"`. The checkout script, its recipe, its calls in the APK and release steps, and its ignore rule are gone
- [x] The Android build takes the Java classes from the checkout cargo uses, not from a folder in the repository
- [x] Back goes back through `back`
- [x] Caddie handles being recreated by Android, now that the fork restarts GPUI in that case
- [x] The dependency policy allows this one git source, and passes
- [x] `just gpui-update` follows the six steps of the spec, using the check and APK recipes. The four runs of the testing section were done
- [x] README and coding standards no longer describe the pinned checkout
- [x] Before starting, no other session is working in the repository. `~/dev/gpui` is a link to it. Nothing is pushed

## Comments

Merged into the app's local `main`, not pushed. Back, the dialogs, export and import, and typing after a recreation were checked on a phone in ticket 07. An import interrupted by a recreation and an update download across one were not.
