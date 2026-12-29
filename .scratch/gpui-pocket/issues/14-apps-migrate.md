# 14: The apps migrate once

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** Cap, Pill, Caddie and the jp-audio prototype build on Pocket and work as before.

**Blocked by:** 13

**Status:** ready-for-agent

- [ ] One commit series per app: address, crate name, features, manifest, Kotlin sources, dependency policy, notices, update recipe
- [ ] `just gpui-update` works with the new address
- [ ] Each app is checked on a phone: launch, typing, Back, recreation, file import where it exists
- [ ] An installed app updates without losing its data
- [ ] The temporary fix branch, if any, is deleted once its fixes are on the Main Line
- [ ] The specs of the other apps and of the releases name the new project
- [ ] Nothing is pushed in an app without the owner's agreement
