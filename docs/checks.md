# Checks with the example

This is the "before and after" of the Kotlin conversion: run it on the commit before a conversion and on the commit after, and compare.

The results below were observed on 2026-12-29 on the Android 17 emulator (API 37, x86_64, 16 KB pages, Gboard). "Defect" lines describe what happens now: a conversion is right when it behaves the same. What an emulator cannot show (sound, vibration felt, speech, picture, swipe gestures, a real keyboard on a phone) is still unobserved.

## Emulator

`scripts/emulator.sh` runs a headless emulator as `emulator-5580`, one at a time, with 3 GB of RAM, 4 cores (`POCKET_MEMORY_MB`, `POCKET_CORES`) and no snapshot. Android 17 raises the guest to 4 GB unless `POCKET_MEMORY_MB` is set, and 2 GB is too little (the keyboard gets killed). If the emulator dies with a segmentation fault once GPUI draws, set `POCKET_GPU=lavapipe`. `POCKET_SDK` (default `~/.cache/pocket-sdk`) is an SDK holding `emulator/` and x86_64 system images; the AVD is created there on first use.

```bash
scripts/emulator.sh start 37.2   # prints the serial once booted
(cd example && ANDROID_ABI=x86_64 ./build.sh android --emulator)
ANDROID_SERIAL=emulator-5580 scripts/phone-check.sh
scripts/emulator.sh stop
```

The API 26 image boots, but the example cannot open its window there: it has no Vulkan, and the OpenGL ES renderer fails with `BadAlloc` / `already connected`, then Android reports "not responding" on the first touch. Check Android 8 on a phone.

Name the emulator in every `adb` call when phones are attached. Keep the SDK's own `platform-tools` out of the way: an `adb` of another version restarts the server every device hangs off, so make `$POCKET_SDK/platform-tools/adb` a link to the `adb` you use.

## Before you start

- Install the example (`example/build.sh android`, or `adb install -r <apk>`). Its id is `io.github.c_noblet.gpui_pocket.example`.
- `ANDROID_SERIAL=<serial> scripts/phone-check.sh` runs the scriptable steps and prints `pass`, `fail` or `by hand` per check. Screen names after it run only those (`scripts/phone-check.sh webview maps`). It never unlocks the phone or clears app data.
- To open one screen: `adb shell am force-stop <id>`, then `adb shell am start -n <id>/io.github.c_noblet.gpui_pocket.GpuiActivity -a android.intent.action.VIEW -d gpui://<name>`.
- A call screen shows `result: <button>: ok <value>` or `result: <button>: error <message>`. It reads `running` while a call waits.
- `ok` only says the call returned. Many Java helpers swallow exceptions, so an `ok` can hide a failure: look at the phone too.
- Write down the device, the Android version, the keyboard and the date.

"Needs" lists permissions, accounts and private data. "None" means none of the three.

## System screens

### Index (no link)

- Steps: launch from the home screen; open any screen; press Android Back; press Back again.
- See: a button per screen; Back returns to the index; Back on the index leaves the app.
- Cannot prove: anything about a gesture navigation swipe unless you use one.
- Needs: none.

### `text-input`

Fields: Plain, Sentences, Words, Characters, Email, Phone, Number, URL, Decimal, Terminal, Password, Multi-line, Done, Go, Search, Send, Next, Previous. The last eight events show above them.

- Steps, per field: tap it, look at the keyboard and its return key, type, delete.
- See: the keyboard matches the field; the text appears in the field and `commit`, `compose` or `key` lines appear in the log.
- Steps, on each keyboard at hand (Samsung on Android 8, Gboard on Android 11):
  1. Plain field: type a word and accept a suggestion; type `é`, `ç` and an emoji; glide or compose a word.
  2. Delete everything, then press Backspace once more on the empty field. See: a `key backspace` line.
  3. Select part of the text with the keyboard's cursor controls, then type over it.
  4. Password field: see dots, no suggestion and no learning. The log shows what was typed, so type made-up text only.
  5. Terminal field: no suggestion or autocorrect; Enter adds a line.
  6. Multi-line field: Enter and Shift+Enter add a line.
  7. Done, Go, Search, Send, Next, Previous fields: the return key shows that action; pressing it logs `key enter`. No field moves the focus by itself.
  8. Sentences field: the shift key is on in the empty field, off after a letter and in the middle of a sentence, on after `. `; it follows a caret moved by the keyboard. Turn it off by hand and type: the letter is small. Words: on after each space. Characters: always on. The other fields never turn it on.
  9. Press Back with the keyboard up: the keyboard closes and the screen stays.
- Observed for capitals (Gboard, Android 17, 2026-12-31), on fields with `Sentences` and `Words`: all of step 8 but `Characters`, and also after a deletion, a line break, a text changed by the app and a caret moved by a tap.
- Observed for capitals (Samsung keyboard, Android 8.0, 2026-12-31), same fields: all of step 8 but `Characters`, and also after a deletion and a text changed by the app. The keyboard's own setting "Auto capitalise" must be on. One press of its shift key locks the capitals and the next one cancels them, as in Samsung's calendar.
- Observed for a text changed by the app in the middle of a composed word (2026-12-31): emptied and replaced, by a button and without a touch, no letter of the old word comes back and the capital follows. Samsung keyboard with predictive text on, Android 8.0; Gboard in Japanese, Android 17. Gboard in English commits each letter there, so it composes nothing.
- Observed (Gboard, Android 17): each field opens its keyboard and return key; on-screen keys log `commit`; Backspace on empty logs `key backspace`, Return `key enter`; Back closes the keyboard first. Accented letters, emoji, glide, suggestions and selection were not tried.
- Script: types `abc` in the Plain field and `secret` in the Password field with `adb shell input text`.
- Cannot prove: the fields have no caret movement or touch selection, so nothing about selection handles. `input text` sends key events and bypasses the keyboard's input connection.
- Needs: none.

### `lifecycle`

- Steps: note the values; press Add one; press Show keyboard, then Hide keyboard; press HOME and return; recreate the Activity (`am start -f 0x10008000` with the screen's link, or the developer option "Don't keep activities"); toggle the system dark theme; rotate.
- See: `count` stays at its value through HOME and recreation; `entry point runs` grows by one at each recreation; `safe area` clears the status and navigation bars; `keyboard inset` (from GPUI's window insets) is above 0 with the keyboard up (336) and 0 after; `keyboard height` (`keyboard_height()`) matches the inset (336 on the emulator); `font scale` follows the system setting while `count` stays (observed with `adb shell settings put system font_scale 2.0`; the example does not resize its text); `appearance` and the colours follow the theme; `window` swaps on rotation; `window active: true` after returning. On Android 8 to 10: with the keyboard up `keyboard inset` and `keyboard height` are above 0 and `safe area` keeps the bottom it had without it, in portrait, in landscape and after a rotation with the keyboard up. Observed on a phone with Android 8.0 (no navigation bar), 2026-12-30: 291 in portrait, 221 in landscape, 0 once closed.
- Cannot prove: state after the process is killed (the counter is in memory on purpose); an inset on a phone without a cutout.
- Needs: none. The theme and rotation are phone settings, so they are by hand.

### `links`

- Steps: Open web link; return; Open mail link; return; Open refused link; Copy; Paste; Incoming link. Then, with the app open, send `am start -a android.intent.action.VIEW -d gpui://again <id>` and press Incoming link.
- See: the browser, then the mail app; nothing for the refused link; `pasted Some("copied from the gpui-pocket example")`; `launch Ok(Some("gpui://links")), latest Some("gpui://links")`, then `gpui://again` in both, with the screen unchanged.
- Cannot prove: that another app reads the clipboard (paste into one by hand).
- Needs: a browser and a mail app. No account.

### `accessibility`

- Steps: with TalkBack on, swipe through the screen and activate each control; adjust Level with the volume keys or the TalkBack action menu. On Message, double-tap and hold, then run Archive and Mark unread from TalkBack's actions menu. With a keyboard (or `input keyevent 61`), press Tab repeatedly, then Shift+Tab, and Enter on a button.
- See: each control is announced with its name, role and state; `check box true`, `switch true`, `level 1`, `First pressed`. Message is read with "double-tap and hold to delete the message" and gives `long press: delete`, `action: archive`, `action: mark unread` (unobserved so far, as are the labels and the menu). Tab reaches First, Second, Third in that order although Third is drawn first.
- Cannot prove: speech quality and focus highlight from a script.
- Needs: TalkBack for the spoken part.

### `pickers`

- Steps: Pick one file; Pick several files; Pick a directory; New path. Cancel one of them.
- See: names with their size in bytes, which proves the copies can be read; `cancelled` after cancelling; Pick a directory answers `error Android file prompts support files only...`; New path answers `ok None`.
- Observed: all as above.
- Cannot prove: every provider (try Downloads and a cloud one); what happens if the process dies while the picker is up.
- Needs: a made-up file on the phone. Do not pick a private one.

### Screen reader announcements

- Steps, on `accessibility` with TalkBack on: Change live text, without touching the line; Announce.
- See: does TalkBack read "live region: 1" after the first button? It should say "Announced by Pocket" after the second. On the emulator, without TalkBack: Announce raised an announcement event with that text, and the live text raised a text change from its node. What TalkBack says is not observed.

### `native-view`

- Steps: Create view; rotate; Remove view; Create view; press Back; open the screen again.
- See: `ok PlatformView(1)` and an empty space under the result line. The light grey rectangle shows and follows rotation (observed). Remove and Back take it away. A native view is clipped to what GPUI shows of its element: scrolled under the header, the camera preview, the video and a web page are cut there and hidden once out (observed). What GPUI draws over the element stays under the view.
- Cannot prove: that a native view receives touches (use `webview`), or z-order with GPUI content.
- Needs: the `native_views` meta-data, which the example sets. Without it, Create view answers an error that names it.

## Package screens

### `audio`

- Steps: New player; Load tone by path; Loop; Play; Is playing; Position; Duration; State; Half volume; Faster; Seek; Pause; Stop; Load tone by URL; Play; Drop player.
- See: a beeping tone made by the app; `Load tone by path: ok Some(2000)` or close; `Is playing: ok true`; volume and pitch change by ear.
- Changed since observed, not tried by hand: after Drop player, and before a load, calls answer errors. Playing goes on after HOME, as before.
- Observed: every call as above (`Is playing: ok false` after Stop and after loading again for a short tone); sound not heard.
- Cannot prove: a network stream.
- Needs: none. It makes sound.

### `battery`

- Steps: press the four buttons, unplugged and plugged.
- See: a level from 0 to 100 matching the status bar; `Charging`, `Discharging` or `Full`; save mode matching the setting.
- Cannot prove: states the phone is not in.
- Needs: none.

### `calendar` (emulator only, made-up data)

- The screen refuses on a physical device with `only runs on an emulator with made-up data`.
- Steps: add a local or test calendar; grant both permissions with `pm grant`; Calendars; Create event; Events; Delete event; Events.
- See: the calendar's name; an id; `1 events: gpui-pocket example event`; `ok true`; then `0 events`.
- Cannot prove: synced accounts, recurring or all-day events. Titles holding `|` or a newline are known to break the parsing.
- Needs: READ_CALENDAR, WRITE_CALENDAR; private data.

### `camera`

- Steps: grant CAMERA; List cameras; Create camera; Start preview; Take picture; Start video; Stop video; Torch on; Flash off; Lock focus; Auto focus; Lock exposure; Auto exposure; Zoom range; Zoom in; Switch to front; Take picture; Stop preview; Dispose camera. Then start a preview and a video, press HOME, return, Stop video, Start preview. Repeat with a recreation.
- See (observed on the emulator except flash, locks and recreation of a recording): the preview shows; Take picture answers a size and a path in the cache; zoom and Switch to front change the preview; the locks hold while the phone moves. The camera indicator goes off on HOME; Stop video then answers the recorded file; calls answer that the camera was released until Start preview.
- Errors that are expected: Take picture without a preview, while recording, or right after Start preview; Torch or a lock on a camera that has none.
- Observed before the rewrite: create and video worked, Take picture failed, HOME left the camera open.
- Frames, steps: Create camera; Start preview; Start frames; read the `frames:` line and compare the grey picture with the preview in portrait and in both landscapes; Stop frames; Start frames; Stop preview; Start preview; HOME, return, Check camera, Start preview; Switch to front; Start video, Stop video; Create camera, Start frames, Start preview. Open the camera ten times and compare the app's threads and open files before and after. Refuse or revoke CAMERA and press Create camera.
- Frames, see (observed on the emulator, Android 17, 2026-12-31): `640x480 rotation 90 mirrored false` in portrait, rotation 0 and 180 in the two landscapes, 270 and `mirrored true` for the front camera; the grey picture matches the preview each time, and the preview stays upright for a screen turned while the emulator stays in portrait. `frames: none` after Stop frames, Stop preview, HOME and during a recording; they come back after it, and after Start preview. Check camera after HOME answers that the camera was released. A revoked permission answers `the camera permission is not granted`. Take picture still answers a 640x480 file. Ten cameras in a row left the file descriptors as they were; the framework's `CameraDeviceExe` threads grew to 13 and went back to 1 after a forced garbage collection. The rate was 5 to 10 frames per second with preview and picture on screen and about 25 with both scrolled away, on a software renderer.
- Frames, see (observed on a Galaxy S7 edge, Android 8.0, 2026-12-31, the example set to `ResolutionPreset::High`): 1280x720, rotation 90, 0, 270 and 180 for the four turns of the screen, 270 and `mirrored true` for the front camera; about 25 frames per second in light and 16 in the dark; the light and dark sides of the grey picture are those of the preview. Picture, video, HOME and return, and a revoked permission as on the emulator. Ten cameras in a row left threads and file descriptors as they were.
- Frames, not tried: sharpness on a printed or shown code, a camera taken by another app or disabled by a policy, a camera without continuous focus, Android 11, iOS (compiled only).
- Drawing over the preview: GPUI cannot draw above a native view. The yellow rectangle of the screen is over the picture GPUI draws from the frames.
- Cannot prove: picture quality and orientation (neither pictures nor videos carry a rotation).
- Needs: CAMERA.

### `clipboard`

- Steps: Set text; Get text; Has text; paste into another app.
- See: `Get text: ok Some("set by the clipboard screen")`, `Has text: ok true`, the same text in the other app.
- Observed: all as above; the keyboard offers the copied text.
- Android 8: before the clipboard became Rust, the three calls answered `error ... Looper.prepare()`; they should now answer `ok` (unproven on a phone).
- Cannot prove: a background read, which Android 10 refuses.
- Needs: none.

### `connectivity`

- Steps: press the button on Wi-Fi, on mobile data, and in airplane mode.
- See: `Wifi`, `Cellular`, `None`.
- Cannot prove: Ethernet or VPN, both reported as `Wifi`.
- Needs: none.

### `contacts` (emulator only, made-up data)

- The screen refuses on a physical device.
- Steps: add a contact "Ada Example" with a made-up phone and address; grant READ_CONTACTS; All contacts; Search Ada; First contact.
- See: the count and names; the phone and e-mail of the first one (`emails []` for a contact without any). The address is not shown.
- Cannot prove: large or synced address books.
- Needs: READ_CONTACTS; private data.

### `deeplink`

- Steps: open with `gpui://deeplink`; Launch link; Latest link; Count new links; `am start -a android.intent.action.VIEW -d gpui://again <id>`; Links counted; Latest link; Launch link.
- See: `Some("gpui://deeplink")` twice; `Links counted: ok 1`; Latest link then `gpui://again` (before this fix it stayed `gpui://deeplink`); Launch link then `gpui://again`.
- Observed: all as above.
- Cannot prove: links from a browser or another app.
- Needs: none.

### `device_info`

- Steps: press the button.
- See: maker, model and Android version of the device; `physical true` on a phone, `false` on an emulator (observed: `Google sdk_gphone16k_x86_64 OS 17 name emu64xa16k physical false`). The name is the device's code name.
- Cannot prove: the emulator detection on every image.
- Needs: none.

### `file_selector`

- Steps: Save text, choose Downloads; Open file (that file); Open file and pick one over 1 MiB; Open files (a small one and a large one); Save path; Directory path; cancel one of each.
- See: `ok Some(SavedFile { name: "example.txt", ... })` and a file holding `saved by the gpui-pocket example`; `<name> of Ok(<size>) bytes at /data/...`; `error <name> is larger than the limit of 1048576 bytes`, for Open files too; a `content://` address for save path and directory; `ok None` or `cancelled`. Observed on a phone with Android 8.0, 2026-12-30: Save text, a cancelled one, Save path and the limit of Open file.
- Steps, process death during an export: open the screen with `am start -n <id>/io.github.c_noblet.gpui_pocket.GpuiActivity -a android.intent.action.VIEW -d gpui://file_selector`; Save text; with the picker in front, end the process with `adb shell run-as <id> kill -9 $(adb shell pidof <id>)` (debuggable build) and check that `pidof` prints nothing; choose a folder and save.
- See: the app comes back; the result line reads `recovered saves: [RecoveredSave { suggested_name: "example.txt", outcome: Ok(...) }]` (leave the screen and open it again if it does not); the file holds the text; no empty file stays. Then `adb shell run-as <id> ls no_backup/gpui-saves` lists nothing of this save. Observed, with the three steps below, on a phone with Android 8.0, 2026-12-30.
- Steps: the same, but press Back in the picker after the `kill`. See: no file, nothing recovered, nothing listed.
- Steps: the same with Save path. See: no empty file stays, and the recovered outcome is an error.
- Steps: the same with Open file. See: `a request was lost`.
- `adb shell am kill <id>` does not end the process while the picker is over it (Android 8.0).
- Cannot prove: that every provider deletes on failure; a write that fails (fill the storage, or a cloud folder offline, on a made-up file).
- Needs: a made-up file, and one over 1 MiB.

### `image_picker`

- Steps: Image from gallery; Several images; Video from gallery; Image from camera; Video from camera; cancel one.
- See: a number as the name (the gallery's); `2: ...` for several; `Video from camera: ok <name>`; `cancelled`. Changed, unproven on a device: a shot from the camera answers `IMG_<number>.jpg` (before, `cancelled`), now through `GpuiCaptureProvider`, on Android 8 and 9 too, and gallery picks are copies in the cache.
- Cannot prove: the picked content.
- Needs: made-up pictures; a camera app. The gallery shows the phone's pictures: by hand only, and pick nothing private.

### `in_app_review`

- Steps: Review available; Request review; return; Open store listing.
- See: `ok true` with the Play Store installed; both open the store page (not the in-app sheet). The listing does not exist, so the store says it is not found.
- Cannot prove: a review.
- Needs: Play Store, and a Google account on the phone to see the page.

### `local_auth`

- Steps: Device supported; Can authenticate; Biometrics; Authenticate, once with success and once cancelled.
- See: booleans matching the phone's enrolled biometrics; the system prompt; `Success`, then `ErrorUserCancelled`.
- On an emulator: set a PIN, enrol a finger in Settings, touch with `adb emu finger touch 1`; observed `Biometrics: [Fingerprint]`, `Success`, `ErrorUserCancelled`.
- From the code, unproven: below Android 10, Can authenticate is `false` and Authenticate shows no prompt.
- Cannot prove: lockout.
- Needs: an enrolled fingerprint or face (private). By hand.

### `location`

- Steps: grant both location permissions; Service enabled; Last known position; Current position (outdoors or near a window); Distance; Bearing; turn location off and repeat Service enabled.
- See: booleans; a position near you, or `error Failed to get current position` after up to 30 s; `Distance: ok 343...` (metres, Paris to London).
- On an emulator, `adb emu geo fix <lon> <lat>` gives the position; Last known position answered `None` first.
- Cannot prove: accuracy.
- Needs: ACCESS_FINE_LOCATION, ACCESS_COARSE_LOCATION; your position is private, do not copy it into a report.

### `maps`

- Steps: Create map; Set center; Set zoom; Satellite; Add marker; Remove marker; Clear markers; Dispose map.
- See: `ok` everywhere. There is no map on Android, only a grey placeholder (not drawn before the window change, unproven since).
- Cannot prove: anything about a map.
- Needs: none.

### `maps_launcher`

- Steps: Maps available; Open coordinates; Open search; Open directions, returning each time.
- See: `ok true` and a maps app at the Eiffel Tower.
- Cannot prove: the behaviour without a maps app.
- Needs: a maps app.

### `media_session` (Android only)

- Steps: Init session; Set metadata; Say playing; look at the notification shade and lock screen; press a headset key; Last action; Say paused; Release session.
- See (unproven on a device): `ok` for Init session; the notification with the metadata and, before Android 13, its buttons; `Last action` shows the headset key or button pressed.
- After Release session, the calls answer errors.
- Observed before the rewrite: Init session failed and no media key arrived.
- Cannot prove: headset keys without a headset.
- Needs: POST_NOTIFICATIONS on Android 13 and later.

### `microphone`

- Steps: grant RECORD_AUDIO; Microphone available; Start recording; speak; Amplitude; Is recording; Pause; Resume; Stop recording. Start again and press HOME, then Back.
- See: `ok "<cache path>"`; an amplitude between 0 and 1 that follows your voice; `Stop recording: ok <ms> ms at <path>`; the indicator goes off after Stop and Back. HOME releases it (unproven on a device): back in the app, `Is recording: ok false` and `Stop recording` answers what was recorded. With no sound the amplitude is 0.0.
- Cannot prove: the sound of the file.
- Needs: RECORD_AUDIO; the recording is private, keep it on the device.

### `network_info`

- Steps: press the button on Wi-Fi and without.
- See: the phone's address on Wi-Fi; name and BSSID `None` (they need a location grant); all `None` without Wi-Fi.
- Cannot prove: the name and BSSID.
- Needs: none. The address is private, do not copy it into a report.

### `notifications`

- Steps: grant POST_NOTIFICATIONS on Android 13 and later; Initialize; Show notification; look at the shade; Cancel notification; Show; Cancel all.
- See: "gpui-pocket / Notification from the example", then gone.
- Observed: all as above.
- Without the permission: Show notification answers `error notifications are off for this app: ...` (unproven on a device; before, it answered `ok` and showed nothing). Nothing is asked.
- Cannot prove: tapping it (no payload or action is attached).
- Needs: POST_NOTIFICATIONS on Android 13 and later.

### `package_info`

- Steps: press the button.
- See: `GPUI Android io.github.c_noblet.gpui_pocket.example version 1.0.0 build 1`.
- Cannot prove: nothing else.
- Needs: none.

### `path_provider`

- Steps: press the four buttons.
- See: paths under `/data/.../io.github.c_noblet.gpui_pocket.example`; Documents and Support are the same; Temporary is a `tmp` folder that may not exist yet.
- Cannot prove: that the folders are writable, except Temporary through `audio`.
- Needs: none.

### `permission_handler`

- Steps: with nothing granted, Check camera; Camera rationale; Request camera and refuse; Camera rationale; Request camera and microphone and accept; Check camera; Location service; Open settings.
- See: `Denied`; the system dialogs; `Granted` (refused twice, a request answers `PermanentlyDenied` without a dialog); `Enabled` or `Disabled`; the app's settings page.
- Cannot prove: the other permissions.
- Needs: CAMERA, RECORD_AUDIO. The dialogs are by hand; revoke in settings to run again.

### `sensors`

- Steps: press the five buttons.
- See: availability flags matching the phone; values for each reading the phone has (about 9.8 on one axis of the accelerometer at rest), `None` for a missing sensor.
- Observed: all four read values on the emulator (they were always `None` before).
- Cannot prove: the accuracy of a value.
- Needs: none.

### `share`

- Steps: Share text; Share with title; Share address; close the sheet each time.
- See: the share sheet with the text or address; `ok ()` as soon as the sheet opens; Share with title shows the title in the sheet.
- Cannot prove: what the receiving app gets (share into a notes app once).
- Needs: none.

### `shared_preferences`

- Steps: Clear all; Set string; Set number; Set flag; Get string; Get number; Get flag; Has string; force-stop and reopen; Get string; Remove string; Get string.
- See: `Some("kept")`, `Some(42)`, `Some(true)`, `true`; the same after the restart; `None` after removing.
- Cannot prove: a write failure, which answers `ok`.
- Needs: none.

### `url_launcher`

- Steps: Can launch web link; Can launch unknown scheme; Launch web link.
- See: `ok true`, `ok false`, then the browser.
- Observed: all as above; a fresh browser shows its welcome screen.
- Cannot prove: every scheme.
- Needs: a browser.

### `vibration`

- Steps: Can vibrate; Vibrate; each haptic.
- See: `ok true` on a phone; a vibration felt for each.
- Cannot prove: from a script, that anything moved. Calls always answer `ok`.
- Needs: none. Touch feedback must be on in the phone's settings.

### `video_player`

- Steps: New player; Choose video; Load by URL; Play; Position; Duration; Video size; Is playing; Half volume; Faster; Seek; Loop; Pause; Dispose player. Then New player, Load by path, and Show surface, Hide surface.
- See: a picked video loads by path and by address, with its duration and size; Show surface shows it above the buttons and Hide surface removes it; Dispose player answers `ok`. Observed on the emulator.
- Observed before the rewrite: picked videos failed to load, and Dispose player failed off the UI thread.
- Cannot prove: streams.
- Needs: a made-up video on the phone.

### `webview`

- Steps: Load local page; type in the web field; tap the link; Go back; Run script; Reload; Stop loading; Dismiss; Load web page; rotate; press Back. This is the screen for touches on a native view (ticket 10).
- See: `ok loaded` and the page. Run script changes its first line; Go back, Reload and Stop loading act on it; a tap in the field opens the keyboard. Dismiss and Back take it away.
- Observed on the emulator: the page is drawn; script, typing, Reload, Dismiss and Back work.
- After the change also check: text input, lifecycle (HOME and back), rotation and accessibility, since GPUI draws into a `SurfaceView` when `native_views` is on.
- Cannot prove: media or downloads in the page.
- Needs: network for the web page.

## Not shown

Every Package has a screen. Parts that cannot be shown from one: a notification's `payload` and scheduling (not implemented), `ShareResult` (never returned), `request.rs` of `file_selector` (iOS only).
