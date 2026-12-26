# gpui-mobile (shared fork)

The fork of gpui-mobile that every Consumer App builds on. It holds the Android and iOS platform layer for GPUI, with the fixes those apps need.

## Language

**Shared Fork**:
The repository `c-noblet/gpui-mobile`, common to all Consumer Apps and owned by none of them.
_Avoid_: Pill fork, app fork

**Origin Project**:
The project the Shared Fork was made from, `itsbalamurali/gpui-mobile`.
_Avoid_: upstream (in Caddie it names a local checkout), parent

**Main Line**:
The only long-lived line of the Shared Fork. It carries every fix, whichever app asked for it.
_Avoid_: app branch, integration branch

**Consumer App**:
An application that depends on the Shared Fork: Pill, Cap (learn-app), Caddie, jp-audio, Papagei, Archipel, and later Rika and the watch companion.
_Avoid_: client, downstream

**Fork Update**:
The deliberate move of one Consumer App to the newest commit of the Main Line, kept only when that app still passes its checks and builds for Android.
_Avoid_: sync, bump

**Back**:
The Android system gesture or button that leaves the current screen. It is a key of its own.
_Avoid_: Escape

**Escape**:
The Escape key of a physical or on-screen keyboard. It never stands for Back.

**Signing Key**:
The private key that proves an Android release comes from the owner. Each Consumer App has its own, for its whole life: Android refuses an update signed with another one.
_Avoid_: certificate (its public half), debug key

**Key Store**:
The one private folder on the owner's machine that holds every Signing Key. The copies in CI and the backup come from it.
_Avoid_: keystore (one key file), Android Keystore (the phone's own vault)

**Release**:
A version of a Consumer App built and signed by CI from a version tag, for every platform that app declares. It stays a draft until the owner publishes it.
_Avoid_: build, APK
