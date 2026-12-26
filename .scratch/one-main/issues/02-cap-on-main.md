# 02: Cap (learn-app) follows main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** Cap builds on the Main Line, Back works as before, and `just gpui-update` performs a Fork Update.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] The dependency uses `branch = "main"` and the lock file names a commit of `main`
- [ ] Back leaves the current screen through `back`. Decide for Escape on the Linux build: it keeps working there
- [ ] Back with a field focused and the keyboard closed leaves the field, as Escape does today. With the keyboard open, the first Back closes it
- [ ] The interface tests press `back` for Back, and the comment that says Back is reported as Escape is corrected
- [ ] `just gpui-update` follows the six steps of the spec, using the check recipe and the native shell's APK. The four runs of the testing section were done
- [ ] The dependency policy (`cargo deny`) still passes
- [ ] ADR 0006, AGENTS.md and the licence notices no longer speak of a pinned branch or of one branch per fix
- [ ] Work is done in a new worktree. `learn-app-t05` and `learn-app-t07` are not touched, and nothing is pushed
