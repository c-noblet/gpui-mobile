---
status: accepted
---

# One main line for all apps

Each app used to pin its own branch of the fork (`pill`, `learn-app`), so a fix made for one never reached the others and the branches started to disagree. Every fix now goes straight to `main`, and every app depends on `branch = "main"`. Its `Cargo.lock` holds the exact commit and moves only through that app's update recipe, which checks the app and builds its APK first.

## Considered options

- **One branch per app, merged now and then**: rejected, it is what caused the divergence.
- **Updating on every build**: rejected, a fix for one app could break another without warning, and releases would stop being reproducible.
- **A path dependency on the local checkout**: rejected, builds would depend on the state of one folder, and CI could not build.

## Consequences

- A commit on `main` can break an app. That app stays on its locked commit until the problem is fixed, on `main` too.
- `main` is never rebased or force-pushed: lock files point at its commits.
- Android's Back is reported as `back`, and no longer as `escape` as in the origin project. A terminal needs a real Escape. Apps bind `back` themselves.
- `main` no longer follows `itsbalamurali/gpui-mobile`. ADR 0003 settles what was left open here: the project is independent. Each fix still stays in its own commit, free of app-specific code.
- The lint preset applied to the whole crate makes a later return to the origin project harder. This is accepted; the clean-up stays in commits of its own so that fixes can still be picked out.
