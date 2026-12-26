# Signed releases for every app

**Status:** ready-for-agent

## Problem Statement

Each of my apps signs its releases differently: one in GitHub Actions, one on my machine, others not at all. The keys sit in different places. If I lose one, users of that app can no longer update it.

## Solution

Every app has its own Signing Key in one Key Store, with a backup in Bitwarden that has been proven to work. I push a version tag, and CI builds the app for the platforms it declares, signs it with that app's key, and prepares a draft Release for me to publish.

## User Stories

1. As the owner, I want all Signing Keys in one private folder, so that I know where each one is.
2. As the owner, I want one key per app, so that a leak or a loss touches one app only.
3. As the owner, I want published apps to keep their current key, so that their users can still update.
4. As the owner, I want a key created with one command, so that all keys have the same shape and strength.
5. As the owner, I want a text ready to paste in a Bitwarden note, so that the backup takes a minute.
6. As the owner, I want to restore a key from that note and see it is identical, so that I trust the backup.
7. As the owner, I want passwords and keys never printed on screen or in logs, so that no session or agent records them.
8. As the owner, I want to send an app's key to its GitHub repository with one command, so that I do not copy secrets by hand.
9. As the owner, I want each repository to receive only its own key.
10. As the owner, I want a version tag to start the Release, so that I do nothing else.
11. As the owner, I want to start a dry run by hand, so that I can test without publishing.
12. As the owner, I want CI to run for Releases only, so that the free minutes last.
13. As the owner, I want each app to declare its platforms, so that only those are built.
14. As the owner, I want the Release to stay a draft until I publish it.
15. As the owner, I want the Release refused if the certificate is not the expected one, so that a wrong key never reaches users.
16. As the owner, I want the Release refused if the tag and the app's version differ.
17. As the owner, I want the app's code kept away from the key during the build, so that a bad dependency cannot steal it.
18. As the owner, I want every app on GitHub, so that they all use the same CI.
19. As the owner, I want an app to become public later without changing how it is released.
20. As a Pill user, I want updates on desktop to keep their existing signature check.
21. As a user of an installed app, I want to export my data before a change of key forces me to reinstall.
22. As a user, I want a SHA-256 checksum beside each file.

## Implementation Decisions

- **Key Store.** One private folder per app on the owner's machine, readable by the owner only. Each holds the key file, its alias, its password (and the key's own password when it differs), and the SHA-256 of its certificate. The key file is never modified on import.
- **Key scripts.** They live in this repository and take the app's name as an argument, so nothing here special-cases an app. They cover five actions: create, import, prepare the note, check a restore, send to GitHub. They refuse to overwrite an existing key. They pass secrets through files or standard input, never through arguments or output.
- **Backup note.** One note per app: key file in base64, alias, passwords, certificate SHA-256. Bitwarden limits a note to 10,000 characters once encrypted, about 7,400 in plain text, so the script refuses a longer one. It goes through the clipboard, which is cleared afterwards.
- **Watch companion.** Its phone and watch apps count as one app and share one key.
- **Shared workflow.** One reusable workflow in this repository, pinned by full commit in each app. It takes the platforms, the app's build recipe and the expected certificate as inputs, and the key as secrets. It does not depend on GPUI, so a Tauri or Kotlin app can use it until it is rewritten.
- **Jobs.** Check the tag against the app's version; build each platform without secrets; sign the APK in a job that runs none of the app's code; verify; create the draft with checksums. Write access to releases exists only in the last job.
- **Expected certificate.** Each app commits the SHA-256 of its certificate. It is public information.
- **Desktop update signature.** Pill signs its files with minisign too. The workflow supports this as an optional secret. That key goes in the Key Store and in the backup.
- **Triggers.** A `v*` tag or a manual run. Never a pull request, never a plain commit.
- **Builder image.** Pinned by digest. It stays private, and each repository is granted read access.
- **Repositories.** All apps live on GitHub, private at first. Existing Gitea repositories are archived, not deleted. No first push without the owner's agreement for that app.
- **Existing `c-noblet/rika`.** It holds an older, unrelated project. It is renamed and archived, then a new private repository takes the name.

## Testing Decisions

- A good test looks at the result: a signed file accepted by `apksigner`, a restored key identical to the original, a Release refused for the right reason.
- **Key scripts**: run end to end in a temporary folder with throwaway keys, never with the real ones. Include a wrong note, a cut note, an existing key and a wrong password.
- **Workflow**: `actionlint`, then a dry run for each app. Refusals to prove once: wrong certificate, tag different from the version, missing secret.
- **Update path**: the APK of the first CI Release installs over the last published version, without uninstalling, for Pill and Caddie.

## Out of Scope

- iOS, app stores (Play, F-Droid), and code signing certificates for Windows and macOS.
- Making an app public.
- Porting an app to a platform it does not support today.
- Tests on every commit.
- Changing the role of `android-builder`.

## Further Notes

- GitHub's environment secrets with approval may not be available to private repositories on the free plan. Repository secrets are used unless the plan allows better. Anyone who can push a workflow to an app's repository can then read that app's key.
- An app installed with a debug or unknown key must be uninstalled once before its first Release can be installed. This concerns Cap, jp-audio and the watch companion.
- `v0.0.3` of Pill and `v0.2.0` of Caddie are the latest published versions when this is written.
