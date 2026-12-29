---
status: accepted
---

# An independent project named gpui-pocket

ADR 0001 left open whether to stay close to the Origin Project or leave it. We leave: the project becomes `gpui-pocket`, detached from the fork network, and sends nothing back. Our apps need changes the Origin Project may not want (Back as its own key, packages removed or rewritten, no Java), and staying close meant keeping code that nothing here uses. Its pull requests are read about once a month, and useful fixes are taken by hand with credit.

## Considered options

- **A close fork**: rejected, every clean-up would be weighed against a merge that may never happen.
- **No more look at the Origin Project**: rejected, its open pull requests held fixes we lacked.
- **Keeping the name**: rejected, `gpui-mobile` belongs to a better known project and is taken on crates.io.
- **Users on an equal footing from the start**: rejected, one person cannot support others and finish the apps.

## Consequences

- The Consumer Apps come first until version 0.1. Until then there is only the Main Line, issues and pull requests are closed, and nothing is published on crates.io. Security problems can be reported in private.
- Version 0.1 comes when Cap, Pill, Caddie and jp-audio are released with the project, one month has passed with no breaking change and no blocking bug from it, the checks pass on Android 8, Android 11 and a recent version, one `gpui` version change has been carried through, and no Java of ours is left.
- Taking a fix from the Origin Project costs more as the code moves away.
- iOS is experimental: CI must compile it, nobody tests it on a device, and it gains nothing until an app needs it.
- The licence becomes Apache-2.0 alone, one of the three the Origin Project offers, and the one `gpui` uses. Credits and modification notices stay.
- The old address redirects as long as no other repository takes the name `c-noblet/gpui-mobile`. Commits already locked by the apps rely on it.
- The history is kept, and the Main Line is still never rewritten.
