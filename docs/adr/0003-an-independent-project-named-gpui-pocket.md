---
status: accepted
---

# An independent project named gpui-pocket

ADR 0001 left open whether to stay close to the Origin Project or leave it. We leave: the project becomes `gpui-pocket`, detached from the fork network, and sends nothing back. Our apps need changes the Origin Project may not want (Back as its own key, packages removed or rewritten, no Java), and staying close meant keeping code that nothing here uses. Its pull requests are read about once a month, and useful fixes are taken by hand with credit.

## Considered options

- **A close fork**: rejected, every clean-up would be weighed against a merge that may never happen.
- **No more look at the Origin Project**: rejected, its open pull requests held fixes we lacked.
- **Keeping the name**: rejected, `gpui-mobile` belongs to a better known project and is taken on crates.io.
- **Users on an equal footing from the start**: rejected, one person cannot support others while the project is still taking shape.

## Consequences

- Pocket and Pocket UI are stabilised first, and the Consumer Apps adapt to them, rewritten if needed. Until version 0.1 there is only the Main Line, issues and pull requests are closed, and nothing is published on crates.io. Security problems can be reported in private.
- Version 0.1 is a Git tag on both repositories. It comes when the examples pass on Android 8, Android 11 and a recent version (emulator), no Java of ours is left, and Cap, Pill, Caddie and jp-audio have really migrated and confirmed the API. The watch companion and Rika may add to that proof; they do not hold it back.
- Taking a fix from the Origin Project costs more as the code moves away.
- iOS is experimental: CI must compile it, nobody tests it on a device, and it gains nothing until an app needs it.
- The licence becomes Apache-2.0 alone, one of the three the Origin Project offers, and the one `gpui` uses. Credits and modification notices stay.
- The old address redirects as long as no other repository takes the name `c-noblet/gpui-mobile`. Commits already locked by the apps rely on it.
- The history is kept, and the Main Line is still never rewritten.
