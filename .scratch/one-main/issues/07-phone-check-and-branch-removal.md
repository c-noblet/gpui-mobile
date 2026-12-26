# 07: Check on the phone, then remove the old branches

**Spec:** `.scratch/one-main/spec.md`

**What to build:** Pill and Cap are proven on the Mi 9T Pro with a real keyboard, then the old branches of the fork disappear.

**Blocked by:** 02, 03

**Status:** ready-for-agent

- [ ] Before installing Cap, check what is on the phone: the native build replaces the Tauri build with the same application id. Ask the owner if it holds data. Never uninstall an app to get past a signature error
- [ ] Pill: terminal keyboard without autocorrect, Backspace on an empty input, Enter, Back
- [ ] Cap: password field without suggestions, Done submits, deleting a selection, Back with the keyboard open, then closed, then on a screen above Home
- [ ] Both: activity recreated by Android, then typing again
- [ ] Each check is recorded under `## Answer` with the app commit, the fork commit and a screenshot or log line. Screenshots show nothing private: this repository is public
- [ ] A regression is fixed on `main` and checked again before any branch is removed
- [ ] The `gpui-mobile-pill` worktree is removed once it is confirmed clean
- [ ] Every branch of the fork other than `main` is deleted, locally and on `origin`, only if `git merge-base --is-ancestor` shows it is in `main`. Any other is listed for the owner. Branches of the origin project are not touched
- [ ] The phone is never rebooted
