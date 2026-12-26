# 03: Pill follows main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** Pill builds on the Main Line and `just gpui-update` performs a Fork Update.

**Blocked by:** 01

**Status:** ready-for-agent

- [ ] The dependency uses `branch = "main"` and the lock file names a commit of `main`
- [ ] `just gpui-update` follows the six steps of the spec, using the check recipe, the shared-crates check and the GPUI APK. The four runs of the testing section were done
- [ ] The terminal still ignores `back` and still encodes Escape
- [ ] The dependency policy (`cargo deny`) still passes
- [ ] ADR 0004, AGENTS.md, the third-party notices and the policy comment no longer speak of the `pill` branch
- [ ] Work is done in a new worktree. `pill-gpui-02` is not touched, and nothing is pushed
