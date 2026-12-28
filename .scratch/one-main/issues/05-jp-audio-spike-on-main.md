# 05: The jp-audio spike follows main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** The jp-audio GPUI spike builds on the Main Line, and the future app is told to use it. The spike is throwaway, so it gets no update recipe.

**Blocked by:** 01

**Status:** resolved

- [x] The change happens between two measurements of the spike, never during one. Results already recorded keep the commit they were measured on
- [x] The spike's dependency uses `branch = "main"`, its lock file names a commit of `main`, and its APK builds
- [x] ADR 0005 and the GPUI rewrite spec of jp-audio name the Main Line, and ask for a `gpui-update` recipe when the real shell is created
- [x] The uncommitted changes in jp-audio's main checkout are left as they are, and nothing is pushed

## Comments

The spike moved to `39694ec` before its 30 minute locked-screen run, as decided by the owner. The recreation and swipe results were measured on `b309cb7`. The new APK builds and was not run on a phone.
