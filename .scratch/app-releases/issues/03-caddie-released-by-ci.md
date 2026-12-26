# 03: Caddie is released by CI

**Spec:** `.scratch/app-releases/spec.md`

**What to build:** A version tag on Caddie produces a signed draft Release through the shared workflow. This builds the workflow, for Android first.

**Blocked by:** 02, and ticket 04 of `.scratch/one-main/` (Caddie follows main)

**Status:** ready-for-agent

- [ ] The shared workflow exists here, passes `actionlint`, and Caddie calls it pinned by full commit
- [ ] Caddie's repository can pull the builder image, and holds only its own key. The owner confirms before the key is sent
- [ ] The key is absent from the build job. The signing job runs none of the app's code
- [ ] Refusals are proven: wrong certificate, tag different from the version, missing secret
- [ ] The draft holds the APK and its checksum. The owner publishes it
- [ ] The APK installs over the published 0.2.0 without uninstalling, and the lists are still there
- [ ] Caddie's local release script and recipe are removed, and its README is updated
- [ ] The minutes used by one Release are written under `## Answer`
