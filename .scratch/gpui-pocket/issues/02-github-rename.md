# 02: The repository is gpui-pocket, on its own

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Visitors find an independent project named gpui-pocket. Commits locked by the apps still build.

**Blocked by:** 01

**Status:** resolved

- [x] The owner confirms the rename, then confirms again leaving the fork network, which is likely irreversible. What each step loses is checked in GitHub's documentation first
- [x] A fresh clone of each app builds from its lock file through the old address, with an empty cargo cache
- [x] No repository takes the old name
- [x] Issues are off, pull requests are limited to collaborators as far as GitHub allows, private vulnerability reports are on
- [x] CI runs on the new repository, macOS jobs included

## Answer

Renamed on 29 December 2026 with the owner's agreement. Cap, Pill and Caddie fetch their locked commit through the old address with an empty cargo cache. Issues are off, pull requests are for collaborators only, private vulnerability reports are on. The owner left the fork network the same day: branch, tags, settings and the apps' locked commits were checked after. The iOS jobs got a runner and passed on the evening of the same day.
