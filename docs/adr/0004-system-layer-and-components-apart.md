---
status: accepted
---

# The system layer and the components live in two repositories

`gpui-pocket` holds what makes GPUI run on a phone: platform, input, lifecycle, accessibility and the optional Packages. `gpui-pocket-ui` holds the Components (Material, Glass, shared, and Markdown rendering), and depends on `gpui-pocket`, never the other way round. An app can then take the system layer alone, as Cap, Pill and Caddie do today, and components can change without touching it.

## Considered options

- **One repository**: rejected, 19,000 lines of components would sit in the layer every app depends on, for one app that plans to use them.
- **Dropping the components for gpui-kit**: rejected, gpui-kit is neither Material nor made for touch, and each `gpui` upgrade would wait for it. For the same reason the examples stop using it.
- **A third repository for the Packages**: rejected, three repositories to move together at every `gpui` version is too much for one person.

## Consequences

- Both repositories move to a new `gpui` version together.
- Every Component starts as a Draft and every Package as Unverified. A label changes only with a proof on a real phone.
- Packages are off by default. An Unverified Package that blocks a `gpui` upgrade may be removed.
- Each repository has its own example.
