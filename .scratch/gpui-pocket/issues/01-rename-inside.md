# 01: The code carries the new name

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Pocket builds, tests and runs its example under its new crate name and Android package, with no change of behaviour.

**Blocked by:** The batch of recovered fixes is on `main` and the three apps took it

**Status:** ready-for-agent

- [ ] The last commit before the rename is tagged: apps stay on it until ticket 14
- [ ] Crate, Rust paths, Android package, manifests, JNI names, log tags, CI and documentation use the new names. A search for the old ones finds only credits, history and modification notices
- [ ] Every JNI entry point is checked: a wrong name compiles and fails at launch. The example is launched on a phone and each Package screen opened
- [ ] Both crates cannot be published, and the publish workflow is gone
- [ ] `AGENTS.md`, `CODING_STANDARDS.md` and the templates of modification notices describe an independent project
