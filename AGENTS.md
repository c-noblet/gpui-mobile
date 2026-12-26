# gpui-mobile, shared fork

The Android and iOS platform layer for GPUI, forked from `itsbalamurali/gpui-mobile` and shared by several apps.

## Constraints

- Every fix goes straight to `main`, one commit per fix. No branch per app. See `docs/adr/0001-one-main-line-for-all-apps.md`.
- Never rebase or force-push `main`: the apps' lock files point at its commits.
- Nothing here names or special-cases one app. What only one app needs stays in that app.
- `gpui` and `gpui_renderer_wgpu` move together. The apps pin the same `gpui` version, so announce a change of version: every app must follow.
- Android's Back is the key `back`, never `escape`.
- A file changed since the fork carries a modification notice (Apache-2.0, section 4b).
- The release workflow is called by other repositories with their Signing Key. It holds no secret, and no key, password or key location is ever written here. See `docs/adr/0002-releases-signed-in-ci-one-key-per-app.md`.

## Agent skills

### Issue tracker

Specs and tickets are local markdown under `.scratch/`, committed and public. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the root. See `docs/agents/domain.md`.
