# 09: The old copies of the keys are removed

**Spec:** `.scratch/app-releases/spec.md`

**What to build:** Signing Keys exist only in the Key Store, in Bitwarden, and in the repository of their app.

**Blocked by:** 02, 03, 04, 06

**Status:** ready-for-human

- [ ] Before each removal, the copy is compared with the Key Store and the backup check of ticket 02 is confirmed
- [ ] The old locations of the Pill, Caddie and Rika keys are emptied, with the password files beside them
- [ ] Recipes and docs that used those locations use the Key Store or are removed
- [ ] The owner confirms each deletion
- [ ] The `android-builder` README describes the new folder layout
