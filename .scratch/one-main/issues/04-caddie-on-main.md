# 04: Caddie follows main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** Caddie leaves the origin project for the Main Line. It gets the keyboard and activity fixes, Back works, and `just gpui-update` performs a Fork Update.

**Blocked by:** 01, and the merge of Caddie's `feat/icons-ux` branch into its main

**Status:** ready-for-agent

- [ ] The fork is a git dependency with `branch = "main"`. The checkout script, its recipe, its calls in the APK and release steps, and its ignore rule are gone
- [ ] The Android build takes the Java classes from the checkout cargo uses, not from a folder in the repository
- [ ] Back goes back through `back`
- [ ] Caddie handles being recreated by Android, now that the fork restarts GPUI in that case
- [ ] The dependency policy allows this one git source, and passes
- [ ] `just gpui-update` follows the six steps of the spec, using the check and APK recipes. The four runs of the testing section were done
- [ ] README and coding standards no longer describe the pinned checkout
- [ ] Before starting, no other session is working in the repository. `~/dev/gpui` is a link to it. Nothing is pushed
