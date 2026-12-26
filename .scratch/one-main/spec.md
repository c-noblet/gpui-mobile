# One main line for every app

**Status:** ready-for-agent

## Problem Statement

I build several mobile apps on my fork of gpui-mobile. Each app uses its own branch or an old commit, with its own fixes. A keyboard bug fixed for Pill is still there in Cap. Caddie has none of my fixes, because it builds from the origin project. The branches also disagree on what the Back button sends.

## Solution

The Main Line of the Shared Fork carries every fix. Every Consumer App depends on it. One command per app performs a Fork Update: it takes the newest commit, checks the app, builds the APK, and keeps the result only if everything passes.

## User Stories

1. As the owner, I want every fix made for one app on the Main Line, so that all my apps benefit from it.
2. As the owner, I want to commit a fix straight to the Main Line, so that there is no branch to manage per app.
3. As the owner, I want one command in each app that takes the newest Main Line, so that updating is not a manual edit.
4. As the owner, I want a Fork Update to run the app's checks and build its APK, so that breakage in Android-only code is seen at once.
5. As the owner, I want a failed Fork Update to put the previous lock file back, so that the app still builds.
6. As the owner, I want a Fork Update to refuse to run on uncommitted changes, so that my work is never mixed with it.
7. As the owner, I want a Fork Update to commit locally and never push, so that unpushed work is not published by accident.
8. As the owner, I want a Fork Update with nothing new to say so and change nothing.
9. As the owner, I want a release to be reproducible, so that its lock file names the exact commit of the fork.
10. As a Pill user, I want the terminal keyboard without autocorrect, so that commands are typed as I write them.
11. As a Pill user, I want Backspace to reach the terminal when the input holds no text.
12. As a Pill user, I want Enter to send a newline in the terminal, whatever the keyboard shows on that key.
13. As a Cap user, I want password fields that the keyboard neither learns nor suggests.
14. As a Cap user, I want the Done action to submit a field.
15. As a Cap user, I want deleting a selection to remove only that selection.
16. As a user of any app, I want Back to leave the current screen.
17. As a user of any app, I want Back to close the keyboard first when it is open.
18. As a user of any app, I want the app to restart correctly when Android recreates its activity.
19. As a Caddie user, I want the same keyboard and activity fixes as the other apps.
20. As a developer on an app branch still in progress, I want my pinned commit to stay available, so that my build does not break during the switch.
21. As a developer starting Archipel or Papagei on Android, I want their specs to name the Main Line, so that I do not create another branch.
22. As the owner, I want each fix in its own commit, so that I can later offer it to the origin project or stay independent.

## Implementation Decisions

- **Merge.** The `pill` and `learn-app` branches are merged into `main` with real merge commits, never squashed. Every commit an app pins today then stays reachable from `main`. Two tags mark the last commit of each branch.
- **Keyboard.** The two implementations of keyboard settings become one: the keyboard type (terminal included), the secure flag and the action are stored and applied together. A terminal takes neither the Done action nor autocorrect.
- **Done.** The Done action sends Enter, then Escape if nothing handled Enter, as in `learn-app`.
- **Back.** Back is the key `back`. The keyboard no longer sends a separate dismiss event when Back closes it. That event has no sender left after the merge, so its handling is removed.
- **Notices.** Modification notices name the shared fork instead of Pill, and cover the files changed by `learn-app` too.
- **Dependency.** Apps declare the fork with `branch = "main"`. The lock file decides the commit, and builds use the locked version.
- **Fork Update.** Each app has a `gpui-update` recipe with the same steps:
  1. stop if the working tree is not clean;
  2. update only gpui-mobile in the lock file;
  3. stop with a message if the lock file did not change;
  4. run the app's check recipe, then its Android build;
  5. on success, commit the lock file as `chore: update gpui-mobile to <short commit>`;
  6. on any failure or interruption, restore the lock file and exit with an error.
- **gpui version.** It stays at 0.3.0, the version the fork requires. When the fork moves to another version, a Fork Update fails until the app moves too.
- **Caddie.** It drops its checkout of the origin project and takes the fork as a git dependency, like the others. Its Android build takes the Java classes from the checkout cargo uses.
- **Work in progress.** Only the main lines of the apps are switched. Their branches get the change by merging their app's main. Work happens in separate worktrees.
- **Lints.** The owner's Rust preset is applied to the whole crate, after everything else, in separate commits. `unsafe_code` stays allowed.

## Testing Decisions

- A good test checks what the app or its user sees: the key received, the text in the field, the screen shown.
- **Fork**: the existing host unit tests, for the key mapping, deletion ranges and the Done action.
- **Cap**: the existing interface tests. They press `back` where they pressed `escape` to mean Back.
- **Pill, Cap, Caddie**: the check recipe and the Android build. This is what proves the fork's Android code compiles.
- **Fork Update**: run once with a new commit, once with nothing new, once on a dirty tree and once with a check made to fail.
- **Real keyboard**: by hand on the Mi 9T Pro, since no host test covers it.

## Out of Scope

- Moving the watch companion to GPUI. It starts with a prototype on the real watch and has its own spec: if it works, the screens and the protocol move to Rust.
- Moving Rika's interface to GPUI, after jp-audio, with its own spec.
- The GPUI rewrites of jp-audio, Papagei and Archipel, which have their own specs.
- Following the origin project, taking its open pull requests or sending changes to it.
- A new CI job for Android.
- iOS testing.

## Further Notes

- The merge was tried without being kept: three files conflict, all about the Android keyboard. Git does not report the disagreement over Back.
- Cap binds Back and "leave the field" to Escape today, and Caddie binds Back to Escape. Both lose Back on the Main Line until they bind `back`.
- gpui-mobile needs Rust 1.100 or later. The host had 1.97.1 when this was written.
