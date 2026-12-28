# 03: Pill follows main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** Pill builds on the Main Line and `just gpui-update` performs a Fork Update.

**Blocked by:** 01

**Status:** resolved

- [x] The dependency uses `branch = "main"` and the lock file names a commit of `main`
- [x] `just gpui-update` follows the six steps of the spec, using the check recipe, the shared-crates check and the GPUI APK. The four runs of the testing section were done
- [x] The terminal still ignores `back` and still encodes Escape
- [x] The dependency policy (`cargo deny`) still passes
- [x] ADR 0004, AGENTS.md, the third-party notices and the policy comment no longer speak of the `pill` branch
- [x] Work is done in a new worktree. `pill-gpui-02` is not touched, and nothing is pushed

## Comments

Merged into the app's local `main`, not pushed. The terminal code is not on that branch yet: its tests (Back ignored, Escape encoded) pass on the branch that holds it. The Fork Update also runs the licence checks, so that a new dependency cannot be committed with stale notices.
