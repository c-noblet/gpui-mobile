# 02: Every key created and backed up

**Spec:** `.scratch/app-releases/spec.md`

**What to build:** All eight apps have their key in the Key Store and a proven backup. The owner runs this at the keyboard, since it handles real secrets.

**Blocked by:** 01

**Status:** ready-for-human

- [ ] Pill, Caddie and Rika: current keys imported. The originals stay where they are for now
- [ ] For Pill and Caddie, the certificate matches the one of the latest published APK, checked with `apksigner verify --print-certs`
- [ ] Cap, jp-audio, Papagei, Archipel and the watch companion: new keys created
- [ ] Pill's minisign key is added to the Key Store
- [ ] One Bitwarden note per app, pasted by the owner, plus one for minisign
- [ ] The restore check passes for each note, using text copied back from Bitwarden
- [ ] The clipboard and any clipboard history are cleared
