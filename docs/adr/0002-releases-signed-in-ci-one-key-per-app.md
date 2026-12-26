---
status: accepted
---

# Releases are signed in CI, with one key per app

Each app signed its releases its own way, and most had no release key. Every app now has its own Signing Key, kept in one Key Store on the owner's machine and backed up in the owner's password manager. Each GitHub repository receives only the key of its app. One reusable workflow, kept here, builds, signs and drafts the releases of all apps.

## Considered options

- **One key for all apps**: rejected, one leak or loss would hit every app, and the apps already published must keep their key.
- **Signing on the owner's machine**: rejected, some apps also ship on macOS and Windows, which that machine cannot build.
- **A central repository holding every key**: rejected, it needs a token with write access to all the apps, and one leak would expose every key.
- **The workflow in `android-builder`**: rejected, that repository stays private, and a public repository cannot call a workflow kept in a private one. Several apps will become public.

## Consequences

- The workflow is public and holds no secret or key. Apps pin it by commit, because they hand it their key.
- Build and signing are separate jobs. The code of the app and its dependencies never runs next to the key.
- The builder image stays private, since the Android SDK licence limits redistribution. Each app's repository is granted read access to it.
- Losing a key means users must uninstall the app and lose its local data. A key is used only after a restore from its backup has been checked.
