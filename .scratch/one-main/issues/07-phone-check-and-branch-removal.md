# 07: Check on the phone, then remove the old branches

**Spec:** `.scratch/one-main/spec.md`

**What to build:** Pill and Cap are proven on the Mi 9T Pro with a real keyboard, then the old branches of the fork disappear.

**Blocked by:** 02, 03

**Status:** resolved

- [x] Before installing Cap, check what is on the phone: the native build replaces the Tauri build with the same application id. Ask the owner if it holds data. Never uninstall an app to get past a signature error
- [x] Pill: terminal keyboard without autocorrect, Backspace on an empty input, Enter, Back
- [x] Cap: password field without suggestions, Done submits, deleting a selection, Back with the keyboard open, then closed, then on a screen above Home
- [x] Both: activity recreated by Android, then typing again
- [x] Each check is recorded under `## Answer` with the app commit, the fork commit and a screenshot or log line. Screenshots show nothing private: this repository is public
- [x] A regression is fixed on `main` and checked again before any branch is removed
- [x] The `gpui-mobile-pill` worktree is removed once it is confirmed clean
- [x] Every branch of the fork other than `main` is deleted, locally and on `origin`, only if `git merge-base --is-ancestor` shows it is in `main`. Any other is listed for the owner. Branches of the origin project are not touched
- [x] The phone is never rebooted

## Answer

The owner moved these checks from the Mi 9T Pro to a Galaxy S7 edge (Android 8.0, Samsung keyboard). They say nothing certain about Android 9 and later or about Gboard. No screenshot is kept in this repository.

App commits: Cap `30dd923`, Pill `1ab3467` merged in a throwaway tree with the branch that holds the terminal, both on fork commit `a417445`. Caddie `1087b3f`, on `1bf50f5`.

| Check | Result |
|---|---|
| Launch on Android 8, alive after 10 s | pass, all three |
| Pill terminal: no autocorrect, Backspace on an empty input, Enter, Back never sends Escape | pass |
| Cap: password field without suggestions, Done submits, Backspace deletes a selection | pass |
| Back with the keyboard open, closed, then above Home | pass. Android keeps the first Back while the keyboard is open, the app hears nothing |
| Activity recreated, then typing | pass, all three, same process |
| Leave the app and come back | failed: the keyboard showed on a screen with no field. Fixed in `965ae3c`, checked again with Cap and Caddie |

Not checked: rotation, a night mode switch, a secure field with no action.
