# 03: Apache-2.0 alone, with credits

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** The licence is clear, and the origin is credited.

**Blocked by:** 01

**Status:** ready-for-agent

- [x] Only the Apache-2.0 text and the Chromium licence of the vendored code remain. The crate metadata agrees
- [x] A NOTICE file and the README credit the Origin Project, its author and its contributors
- [x] Code taken since the fork is checked: each source allows Apache-2.0
- [x] `cargo deny check` passes

## Answer

GPL and AGPL texts deleted, `license = "Apache-2.0"`, `NOTICE` and the README credit the Origin Project. `cargo deny check` passes. The vendored licences are untouched.

Sources of the code taken since `a6d4262`, licence read from `Cargo.toml` at each cited commit:

- longbridge's gpui-mobile `c24a1308`, `4ab10c3`, `448b250`: `GPL-3.0-or-later OR AGPL-3.0-or-later OR Apache-2.0`, with `LICENSE-APACHE`.
- Origin Project `981d905`, `980138a` (Nicolas Mazzon), `b61adab`, `1ce64a5` (Lumine), `07c381d` (4rna-y): the same three-way choice.

Older code: no GPL-only header or source found. `src/ios/text_system.rs` says it was adapted from the macOS text system; the published `gpui_platform_apple` 0.3.0 that holds it today is Apache-2.0 (the March 2026 source was not read).

The example's icons were Zed's logo, a trademark from a GPL-3.0 repository. Replaced by a plain icon, as the owner chose. The logo stays in the history.
