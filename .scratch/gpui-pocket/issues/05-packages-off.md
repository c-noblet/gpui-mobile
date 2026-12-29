# 05: Packages are off by default

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** An app builds only the Packages it names.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] No Package is in the default features
- [ ] Each Package builds alone, and all of them build together, on Android and iOS. CI checks both ends
- [x] The example turns on what it shows
- [ ] Cap, Pill and Caddie need no change: they already turn the defaults off

## Answer

`default = []`. `clipboard` and `url_launcher` are compiled whatever the features, because GPUI's clipboard and `open_url` go through them on Android. The example names its 23 Packages.

`scripts/check-packages.sh` ran clippy `-D warnings` with no Package, each of the 30 alone and all together: 32 of 32 pass on aarch64-linux-android and on aarch64-apple-ios (stub C compiler, nothing linked). CI builds none and all in its existing jobs; the workflows pass actionlint 1.7.12 but have not run on GitHub, so the second criterion stays open.

No app was built, so the last criterion stays open. None needs a change to build. Those that did not list `clipboard` or `url_launcher` now get the system clipboard and `open_url`; the clipboard also needs `src/packages/clipboard/java` in their Gradle build, and falls back to the in-app one without it.
