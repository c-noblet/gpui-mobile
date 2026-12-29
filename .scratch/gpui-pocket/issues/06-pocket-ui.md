# 06: Components live in gpui-pocket-ui

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Pocket UI is a repository of its own, with its history, its gallery and its checks. Pocket has no component left.

**Blocked by:** 02, 03

**Status:** ready-for-agent

- [x] The extraction keeps authors and dates. The repository of Pocket is not rewritten
- [x] The owner agrees before the new repository is created and pushed
- [x] Material, Glass and shared are all there, each Component labelled Draft
- [x] The element for native views stays in Pocket
- [x] Same licence, lints, CI and agent documents as Pocket
- [ ] The gallery runs on an Android phone

## Answer

Local part done in `~/dev/gpui-pocket-ui` (branch `main`, no remote, no tag). Details: `.scratch/pocket-ui.md`.

- Authors and dates: 95 extracted commits compared with `pocket/rename` through filter-repo's commit map, 0 mismatch; the 87 non-merge commits on the extracted paths are all there. Pocket's repository was not rewritten.
- Components: Material, Glass and shared are in `src/`, every row of the README table is Draft. `hero_card` (Material) and `surface` went with ticket 16.1.
- Native view element: still in Pocket, deleted from the Pocket UI tree (it remains in its history).
- Not proven: nothing pushed and no GitHub repository (owner's agreement), CI never ran, gallery never run on a phone. "Pocket has no component left" is not done: no change was made in Pocket.

Pocket side, on branch `pocket/example`: `src/components` is removed and the native view element is `gpui_pocket::platform_view_element`. Tests and clippy pass without the components.

Published on 29 December 2026 as `c-noblet/gpui-pocket-ui`, with the owner's agreement. Pocket has no component left.
