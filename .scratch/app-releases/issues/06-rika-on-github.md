# 06: Rika moves to GitHub

**Spec:** `.scratch/app-releases/spec.md`

**What to build:** Rika's daily work happens in a private GitHub repository.

**Blocked by:** None (can start immediately)

**Status:** ready-for-human

- [ ] First, a full local backup (`git bundle` of every branch and tag) is made and verified. The Gitea repository could not be read on 2026-12-26, so find out why
- [ ] The older GitHub project is renamed `rika-2025` and archived
- [ ] The history is checked for secrets and for content that must not be published
- [ ] A new private repository `rika` is created. Its visibility is checked before the first push, and the owner agrees to that push
- [ ] A fresh clone builds and passes its tests
- [ ] Releases, scripts and docs no longer point at Gitea. That repository is then archived, not deleted
