# 12: The other Packages in Kotlin

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Permissions, location, notifications, contacts, calendar, authentication, image and file selection, clipboard, maps, review and links work without Java.

**Blocked by:** 08

**Status:** ready-for-agent

- [ ] One commit per Package
- [x] Where a call needs no class of ours, it is made from Rust and the class disappears
- [x] Contacts and calendar are not read on the owner's phones: they stay Unverified, or are checked on an emulator with made-up data
- [x] Labels updated

## Answer

- The classes left are `GpuiRequestActivity`, `GpuiAuthActivity` and `GpuiLocationListener`, besides the core and the media Packages (ticket 11): seen with `dexdump` on the example's APK.
- One commit per Package, except `file_selector` and `image_picker`, which share one.
- Contacts and calendar were not read anywhere: they stay Unverified. Every label stays Unverified, and the README says the rewrite has not been run.
