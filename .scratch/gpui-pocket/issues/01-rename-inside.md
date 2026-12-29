# 01: The code carries the new name

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Pocket builds, tests and runs its example under its new crate name and Android package, with no change of behaviour.

**Blocked by:** The batch of recovered fixes is on `main`

**Status:** resolved

- [x] The last commit before the rename is tagged: apps stay on it or on an earlier commit until they migrate
- [x] Crate, Rust paths, Android package, manifests, JNI names, log tags, CI and documentation use the new names. A search for the old ones finds only credits, history and modification notices
- [x] Every JNI entry point is checked: a wrong name compiles and fails at launch. The example is launched on a phone and each Package screen opened
- [x] Both crates cannot be published, and the publish workflow is gone
- [x] `AGENTS.md`, `CODING_STANDARDS.md` and the templates of modification notices describe an independent project

## Answer

Four commits on `pocket/rename`: crate and Rust paths, Android package, publish workflow removed, documents.

- **Names.** A search for `gpui-mobile`, `gpui_mobile`, `GPUI Mobile`, `dev.gpui` and "shared fork" outside `.scratch/` finds only modification notices, the Origin Project credit in `AGENTS.md`, `GLOSSARY.md` and ADR 0001 and 0003. The iOS example id is `io.github.c-noblet.gpui-pocket.example`: a bundle identifier cannot hold an underscore. `.scratch/app-releases` names the old repository nowhere, so it is unchanged.
- **Publication.** `publish = false` in `Cargo.toml` and `example/Cargo.toml`; `.github/workflows/publish.yml` is deleted.
- **JNI, without a phone.** A script compared the Java sources, the Rust exports and the built APK: 8 `native` methods and 8 exported `Java_io_github_c_1noblet_gpui_1pocket_*` symbols match, 25 classes are in the dex, every class named as a string exists, and no `dev.gpui` string is left in the dex class list or the native library.
- **Checks.** fmt, 98 unit tests and 5 doctests, clippy `-D warnings` (host and Android for the crate and the example, both iOS targets for the crate with stub C compilers), `cargo deny check`, actionlint 1.7.12, `assembleDebug`.

Still open: the tag on the last commit before the rename (fixes may still be added to the batch under phone test), and the launch of the example on a phone with each Package screen opened.

Merged and proven: tag `before-gpui-pocket`, first launch on Android 8.0 (Galaxy S7 edge) without a link or class error, every scripted Package screen opened there and on an Android 17 emulator.
