# 11: Camera, video, audio, microphone and media session in Kotlin

**Spec:** `.scratch/gpui-pocket/spec.md`

**What to build:** The five media Packages work from the example without Java.

**Blocked by:** 08

**Status:** ready-for-agent

- [x] One commit per Package
- [ ] Checked before and after on a phone, headset keys included when one is at hand
- [ ] Release of the camera and the microphone is checked on HOME and on recreation
- [ ] Labels updated

## Answer

One commit per Package (`audio`, `microphone`, `media_session`, `video_player`, `camera`), plus the microphone release on pause and the `image_picker` camera picture. No Java of ours is left: `git ls-files '*.java'` lists the vendored accessibility class only. Built and linted for Android; nothing was run on a device, so the other criteria stay open. Labels: every media Package stays Unverified, with what changed since the emulator run.
