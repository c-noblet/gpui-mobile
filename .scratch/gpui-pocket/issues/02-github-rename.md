# 02: The repository is gpui-pocket, on its own

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Visitors find an independent project named gpui-pocket. Commits locked by the apps still build.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] The owner confirms the rename, then confirms again leaving the fork network, which is likely irreversible. What each step loses is checked in GitHub's documentation first
- [ ] A fresh clone of each app builds from its lock file through the old address, with an empty cargo cache
- [ ] No repository takes the old name
- [ ] Issues are off, pull requests are limited to collaborators as far as GitHub allows, private vulnerability reports are on
- [ ] CI runs on the new repository, macOS jobs included
