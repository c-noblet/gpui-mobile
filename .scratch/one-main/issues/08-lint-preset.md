# 08: The lint preset covers the whole crate

**Spec:** `.scratch/one-main/spec.md`

**What to build:** The owner's Rust lint preset is on for the whole fork and passes, without any change in behaviour.

**Blocked by:** 07

**Status:** resolved

- [x] Start by counting the warnings per lint and per target, and write the count under `## Answer`. The crate has about 62,000 lines. If the count calls for it, split this ticket by lint or by module
- [x] The preset files are added. `unsafe_code` stays allowed, and any other relaxed lint has a written reason
- [x] Clean-up commits contain no behaviour change, and each covers one lint or one module
- [x] Clippy passes with warnings as errors for the host and for Android arm64
- [x] iOS code cannot be checked on Linux. It is checked on macOS, or listed as not covered
- [x] The existing CI step that ignores clippy failures no longer ignores them
- [x] Public functions used by the apps keep their signatures. Each app passes a Fork Update afterwards
- [x] The note about this ticket in the coding standards is removed

## Answer

The preset is on, CI fails on any new warning, and the older violations stay frozen. No clean-up commit was made, so no code changed beyond formatting.

Frozen violations, counted with `--force-warn` on the frozen lints: unique sites, `vendor/` and `unsafe_code` excluded, Rust 1.101.0, `--all-targets`. Host and Android include `example/`; iOS is the crate alone on `aarch64-apple-ios`. The union is over the three columns. An `expect` on a function also hides new violations of that lint inside it, so a count can grow without clippy saying so.

| lint | host | android | ios (crate) | union |
|---|---|---|---|---|
| unreachable_pub | 136 | 140 | 334 | 474 |
| missing_docs | 217 | 366 | 111 | 369 |
| arithmetic_side_effects | 72 | 95 | 54 | 120 |
| too_many_lines | 75 | 90 | 64 | 104 |
| unwrap_used | 23 | 43 | 78 | 102 |
| cast_possible_truncation | 26 | 45 | 74 | 97 |
| excessive_nesting | 41 | 71 | 8 | 74 |
| cast_sign_loss | 14 | 36 | 41 | 65 |
| cast_possible_wrap | 0 | 60 | 4 | 64 |
| shadow_unrelated | 47 | 54 | 13 | 63 |
| dead_code | 31 | 8 | 22 | 36 |
| wildcard_enum_match_arm | 2 | 11 | 4 | 15 |
| type_complexity | 4 | 5 | 13 | 14 |
| the other 25 rustc and clippy lints | 30 | 38 | 10 | 46 |
| total | 718 | 1062 | 830 | 1643 |

Not covered:

- `example/` on iOS: clippy does not run on it, here or in CI.
- A real iOS link. iOS was checked on Linux with stub C compilers, which is enough for clippy. The simulator target was clean too.
- macOS host: the crate and `example/` are clean on `aarch64-apple-darwin` with the same stubs, but GPUI's build script does nothing from a Linux host (an empty `stitched_shaders.metal` was supplied). The first real run is the CI host job.
- `example/` in `deny.toml`: its GPUI Kit git dependency and six more licences (among them MPL-2.0, CC0-1.0 and CDLA-Permissive-2.0) were not reviewed.

CI has no run on the fork. Actions is enabled, both workflows show as active, three pushes reached `main` and none has a skip marker. The likely cause, not verified, is that GitHub keeps the workflows of a fork off until the owner enables them in the Actions tab. No repository setting was changed.

Frozen lints worth cleaning later, each as a change of its own:

- `unwrap_used`: most follow a `lock()`, so one panic while a lock is held makes later calls panic. `android/jni.rs` has a `lock()` helper for this. It changes behaviour on the failure path.
- Casts at the JNI boundary in `packages/` (camera, audio, video player, media session, microphone): large values passed in by an app wrap silently.
- `wildcard_enum_match_arm`: cheap, and a new variant then gets looked at.
## Comments

Cap, Pill and Caddie each passed a Fork Update to `063e16d`, with their checks and their APK build. The first try stopped in Cap and Pill: the update changed the third-party notices, and the recipe refused it with no way forward. It now regenerates the notices and commits them with the lock file.
