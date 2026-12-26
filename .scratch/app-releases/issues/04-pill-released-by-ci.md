# 04: Pill is released by the shared workflow

**Spec:** `.scratch/app-releases/spec.md`

**What to build:** Pill's Release goes through the shared workflow for Android, Linux, macOS and Windows, with its update signatures.

**Blocked by:** 03, and ticket 03 of `.scratch/one-main/` (Pill follows main)

**Status:** ready-for-agent

- [ ] The shared workflow builds the desktop platforms an app declares, and signs with minisign when the secret is present
- [ ] Every check of Pill's current release workflow is kept or its removal is explained: licences, APK verification, previous certificate, exact list of signed files
- [ ] Pill's own release workflow is reduced to the call. The separate Android Node build stays
- [ ] A dry run passes on all four platforms, and its cost in minutes is written under `## Answer`
- [ ] The updater of an installed desktop version accepts the new files
- [ ] The Android app installs over 0.0.3 without uninstalling. If the replacement app is not ready, this is recorded and nothing is published
- [ ] Pill has unpushed commits on main: the owner agrees before they are pushed
