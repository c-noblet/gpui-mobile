# 05: The jp-audio spike follows main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** The jp-audio GPUI spike builds on the Main Line, and the future app is told to use it. The spike is throwaway, so it gets no update recipe.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] The change happens between two measurements of the spike, never during one. Results already recorded keep the commit they were measured on
- [ ] The spike's dependency uses `branch = "main"`, its lock file names a commit of `main`, and its APK builds
- [ ] ADR 0005 and the GPUI rewrite spec of jp-audio name the Main Line, and ask for a `gpui-update` recipe when the real shell is created
- [ ] The uncommitted changes in jp-audio's main checkout are left as they are, and nothing is pushed
