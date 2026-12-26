# 08: The lint preset covers the whole crate

**Spec:** `.scratch/one-main/spec.md`

**What to build:** The owner's Rust lint preset is on for the whole fork and passes, without any change in behaviour.

**Blocked by:** 07

**Status:** ready-for-agent

- [ ] Start by counting the warnings per lint and per target, and write the count under `## Answer`. The crate has about 62,000 lines. If the count calls for it, split this ticket by lint or by module
- [ ] The preset files are added. `unsafe_code` stays allowed, and any other relaxed lint has a written reason
- [ ] Clean-up commits contain no behaviour change, and each covers one lint or one module
- [ ] Clippy passes with warnings as errors for the host and for Android arm64
- [ ] iOS code cannot be checked on Linux. It is checked on macOS, or listed as not covered
- [ ] The existing CI step that ignores clippy failures no longer ignores them
- [ ] Public functions used by the apps keep their signatures. Each app passes a Fork Update afterwards
- [ ] The note about this ticket in the coding standards is removed
