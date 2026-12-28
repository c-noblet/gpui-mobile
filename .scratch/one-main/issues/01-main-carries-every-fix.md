# 01: main carries every fix

**Spec:** `.scratch/one-main/spec.md`

**What to build:** The Main Line holds the fixes of both the `pill` and `learn-app` branches and behaves the same for every app, so that any app can move to it.

**Blocked by:** None (can start immediately)

**Status:** resolved

- [x] `pill` and `learn-app` are merged with merge commits, nothing squashed. Use `origin/learn-app`: the local branch is behind it
- [x] `git merge-base --is-ancestor` confirms that `2a85c10`, `6686e51`, `1b8524b` and `b309cb7` are in `main`
- [x] A keyboard can be asked for with any type (terminal included), secure or not, with any action. A terminal keeps its newline on Enter and has no autocorrect
- [x] Back is reported as `back`; Escape from a keyboard is still `escape`; the dismiss event that no longer has a sender is gone
- [x] Modification notices name the shared fork and cover every file changed since the fork
- [x] Host tests and `cargo fmt --check` pass with Rust 1.100 or later
- [x] Before the push, the Pill and Cap APKs build against the local merge, through a temporary override that is not committed
- [x] Tags `pill-final` and `learn-app-final` mark the last commit of each branch
- [x] `main` and the two tags are pushed to `origin`, without force. Nothing is pushed to the origin project

## Comments

Code verified at `1d4740c`: full `cargo test` and `cargo fmt --check` with Rust 1.101.0, Android target check, and the Pill and Cap APKs. Nothing was run on a phone (ticket 07), and the iOS code was not compiled.

Left as they were in the app branches, to look at during ticket 07:

- A secure field with no action is a single line on Android, so its keyboard may show Done and send Escape when nothing handles Enter.
- On iOS, a terminal keeps its action and autocorrect, and `show_keyboard` keeps the secure entry of the previous field.
