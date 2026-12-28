# 06: Archipel and Papagei name main

**Spec:** `.scratch/one-main/spec.md`

**What to build:** The two apps that have no Android code yet are specified against the Main Line, so that nobody creates a new branch for them.

**Blocked by:** 01

**Status:** resolved

- [x] Archipel's AGENTS.md, spec and Android ticket name `branch = "main"`. The plan for an `archipel` branch made from `pill` is gone
- [x] Papagei's spec and Android ticket name `branch = "main"` instead of a pinned commit
- [x] The first Android ticket of each app asks for a `gpui-update` recipe with the six steps of this spec, and for Back bound to `back`
- [x] Changes these apps need in the fork (QR reading, receiving shared text) are described as commits on `main`
- [x] Nothing is pushed

## Comments

In Archipel, the `gpui-update` recipe and the `back` binding are asked for in ticket 20, the first Android ticket that builds the real app. Tickets 01 and 02 are throwaway prototypes.
