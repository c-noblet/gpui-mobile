# 05: Cap is released by CI

**Spec:** `.scratch/app-releases/spec.md`

**What to build:** Cap gets its first signed Release, for Android.

**Blocked by:** 03, and ticket 02 of `.scratch/one-main/` (Cap follows main)

**Status:** ready-for-agent

- [ ] The native shell can be built unsigned for a Release. Its debug build is unchanged
- [ ] Cap calls the shared workflow and commits its expected certificate. The owner confirms before the key is sent
- [ ] Before anything is uninstalled from the phone: say what data the installed version holds and how to export and import it. If there is no way, stop and ask the owner
- [ ] The dry run passes. Publishing the first version is the owner's decision
- [ ] The release checklist describes the new path
