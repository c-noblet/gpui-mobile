# 01: main carries every fix

**Spec:** `.scratch/one-main/spec.md`

**What to build:** The Main Line holds the fixes of both the `pill` and `learn-app` branches and behaves the same for every app, so that any app can move to it.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] `pill` and `learn-app` are merged with merge commits, nothing squashed. Use `origin/learn-app`: the local branch is behind it
- [ ] `git merge-base --is-ancestor` confirms that `2a85c10`, `6686e51`, `1b8524b` and `b309cb7` are in `main`
- [ ] A keyboard can be asked for with any type (terminal included), secure or not, with any action. A terminal keeps its newline on Enter and has no autocorrect
- [ ] Back is reported as `back`; Escape from a keyboard is still `escape`; the dismiss event that no longer has a sender is gone
- [ ] Modification notices name the shared fork and cover every file changed since the fork
- [ ] Host tests and `cargo fmt --check` pass with Rust 1.100 or later
- [ ] Before the push, the Pill and Cap APKs build against the local merge, through a temporary override that is not committed
- [ ] Tags `pill-final` and `learn-app-final` mark the last commit of each branch
- [ ] `main` and the two tags are pushed to `origin`, without force. Nothing is pushed to the origin project
