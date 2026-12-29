# gpui-pocket

The Android and iOS layer that lets GPUI apps run on a phone, and the components made for it. The owner's apps prove both, and adapt to them.

## Language

**Pocket**:
The system layer, `gpui-pocket`: what an app needs to run on a phone, with nothing to look at. Named `gpui-mobile` until the rename.
_Avoid_: Shared Fork, the fork

**Pocket UI**:
The components built on Pocket, `gpui-pocket-ui`. It depends on Pocket, never the reverse.
_Avoid_: kit, design system

**Origin Project**:
The project Pocket was made from, `itsbalamurali/gpui-mobile`. Pocket is independent of it.
_Avoid_: upstream (in Caddie it names a local checkout), parent

**Origin Watch**:
The monthly reading of the Origin Project's changes, to take useful fixes by hand and with credit.
_Avoid_: sync, merge from upstream

**Package**:
An optional part of Pocket that gives access to one feature of the phone, such as the camera or the clipboard. It is Verified when an app or the example proved it on a real phone, else Unverified.
_Avoid_: plugin, module

**Component**:
A visible element of Pocket UI. It is a Draft until it is Ready: usable by touch, by keyboard and by a screen reader, proven in the gallery on a real phone.
_Avoid_: widget

**Main Line**:
The only long-lived line of Pocket, and of Pocket UI. It carries every fix, whichever app asked for it.
_Avoid_: app branch, integration branch

**Consumer App**:
An application that depends on Pocket: Pill, Cap (learn-app), Caddie, jp-audio, Papagei, Archipel, and later Rika and the watch companion.
_Avoid_: client, downstream

**Pocket Update**:
The deliberate move of one Consumer App to the newest commit of the Main Line, kept only when that app still passes its checks and builds for Android.
_Avoid_: Fork Update, sync, bump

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
