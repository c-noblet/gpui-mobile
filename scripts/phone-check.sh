#!/usr/bin/env bash
# Runs the scriptable steps of docs/checks.md on the device named by
# ANDROID_SERIAL, one line per check: pass, fail or "by hand".
# Usage: ANDROID_SERIAL=<serial> scripts/phone-check.sh [example.apk]
# It does not unlock the device and only touches the example's own id.
set -euo pipefail

: "${ANDROID_SERIAL:?set ANDROID_SERIAL to the device to check}"
export ANDROID_SERIAL

readonly ID=io.github.c_noblet.gpui_pocket.example
readonly ACTIVITY=$ID/io.github.c_noblet.gpui_pocket.GpuiActivity
readonly TRIES=5
readonly SCROLLS=8

failed=0
current=""

pass() { echo "pass     $current: $1"; }
fail() {
    echo "fail     $current: $1"
    failed=1
}
by_hand() { echo "by hand  $current: $1"; }

# Prints the accessibility tree, one node per line. A value holding a double
# quote comes as &quot; up to Android 16 and inside single quotes from Android 17:
# both end up as a plain quote.
dump() {
    adb exec-out uiautomator dump /dev/tty 2>/dev/null |
        sed 's/></>\n</g; s/&quot;/"/g; s/&amp;/\&/g' || true
}

# Waits until some node contains the text.
see() {
    local tree
    for _ in $(seq "$TRIES"); do
        tree=$(dump)
        if grep -qF -- "$1" <<<"$tree"; then
            return 0
        fi
        sleep 1
    done
    return 1
}

expect() {
    local shown=${2:-$1}
    if see "$1"; then pass "$shown"; else fail "$shown"; fi
}

screen_height() {
    adb shell wm size | tail -1 | sed 's/.*x//' | tr -d '\r'
}

# Taps the node with this label, scrolling down until it is on screen.
tap() {
    local node x1 y1 x2 y2 height
    height=$(screen_height)
    for _ in $(seq "$SCROLLS"); do
        node=$(dump | grep -F -- "content-desc=\"$1\"" | head -1 || true)
        if [[ $node =~ bounds=\"\[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\]\" ]]; then
            x1=${BASH_REMATCH[1]} y1=${BASH_REMATCH[2]}
            x2=${BASH_REMATCH[3]} y2=${BASH_REMATCH[4]}
            if ((y2 > y1 && (y1 + y2) / 2 < height * 19 / 20)); then
                adb shell input tap $(((x1 + x2) / 2)) $(((y1 + y2) / 2))
                return 0
            fi
        fi
        adb shell input swipe 300 $((height * 7 / 10)) 300 $((height * 4 / 10)) 400
    done
    fail "no control labelled $1"
    return 1
}

start() {
    adb shell am start -W -n "$ACTIVITY" -a android.intent.action.VIEW \
        -d "gpui://$1" "${@:2}" >/dev/null
}

# The first dumps after a start come before GPUI has built its tree; a tap then
# would scroll past the control it looks for.
wait_for_tree() {
    local tree
    for _ in $(seq "$TRIES"); do
        tree=$(dump)
        if grep -q 'content-desc="[^"]' <<<"$tree"; then
            return 0
        fi
        sleep 1
    done
}

# Opens a screen of a freshly started example.
screen() {
    current=$1
    adb shell am force-stop "$ID"
    start "$1"
    wait_for_tree
}

# press <button> <expected start of the value>
press() {
    tap "$1" || return 0
    expect "result: $1: ok $2" "$1"
}

grant() {
    adb shell pm grant "$ID" "android.permission.$1" >/dev/null 2>&1 || true
}

is_emulator() {
    [[ $(adb shell getprop ro.kernel.qemu | tr -d '\r') == 1 ]] ||
        [[ $(adb shell getprop ro.boot.qemu | tr -d '\r') == 1 ]]
}

check_index() {
    current=index
    adb shell am force-stop "$ID"
    adb shell am start -W -n "$ACTIVITY" >/dev/null
    expect "gpui-pocket example" "starts on the index"
    tap "Lifecycle and insets" || return 0
    expect "entry point runs: 1" "opens a screen by touch"
    adb shell input keyevent KEYCODE_BACK
    expect "gpui-pocket example" "Back returns to the index"
}

check_text_input() {
    screen text-input
    tap "Plain field" || return 0
    sleep 1
    adb shell input text abc
    expect 'text="abc"' "typed text reaches the field"
    screen text-input
    tap "Password field" || return 0
    sleep 1
    adb shell input text secret
    expect '••••••' "password shows dots"
    by_hand "keyboards, suggestions, return key actions, Backspace on empty"
}

check_lifecycle() {
    screen lifecycle
    tap "Add one" || return 0
    expect "count: 1"
    adb shell input keyevent KEYCODE_HOME
    sleep 1
    adb shell am start -W -n "$ACTIVITY" >/dev/null
    expect "count: 1" "state kept through HOME"
    # NEW_TASK | CLEAR_TASK; Android 17 dropped the long options.
    start lifecycle -f 0x10008000
    expect "entry point runs: 2" "Activity recreated"
    expect "count: 1" "state kept through a recreation"
    by_hand "insets, keyboard inset, dark theme, rotation"
}

check_links() {
    screen links
    tap "Copy" && tap "Paste" || return 0
    expect 'pasted Some("copied from the gpui-pocket example")' "copy then paste"
    tap "Incoming link" || return 0
    expect 'launch Ok(Some("gpui://links"))' "launch link"
    by_hand "web, mail and refused links; a link sent while running"
}

check_accessibility() {
    screen accessibility
    tap "Check box" || return 0
    expect "result: check box true" "check box"
    tap "Switch" || return 0
    expect "result: switch true" "switch"
    tap "Level" || return 0
    expect "result: level 1" "level"
    tap "First" || return 0
    expect "result: First pressed" "button"
    by_hand "TalkBack names and states, Tab order"
}

check_pickers() {
    screen pickers
    tap "New path" || return 0
    expect "result: New path: ok None" "New path is not supported"
    by_hand "one file, several files, directory, cancel"
}

check_native_view() {
    screen native-view
    press "Create view" "PlatformView"
    press "Remove view" "removed"
    by_hand "the grey view is visible, follows rotation and goes away"
}

check_simple_packages() {
    screen battery
    press "Battery level" ""
    press "All battery info" "level"

    screen clipboard
    press "Set text" "()"
    press "Get text" 'Some("set by the clipboard screen")'
    press "Has text" "true"

    screen connectivity
    press "Check connectivity" ""

    screen deeplink
    press "Launch link" 'Some("gpui://deeplink")'
    press "Count new links" "handler set"
    adb shell am start -W -a android.intent.action.VIEW -d gpui://again "$ID" >/dev/null
    press "Links counted" "1"

    screen device_info
    press "Device info" ""

    screen network_info
    press "Network info" ""

    screen package_info
    current=package_info
    tap "Package info" && expect "$ID version 1.0.0 build 1" "Package info"

    screen path_provider
    press "Documents directory" '"/data'
    press "Cache directory" '"/data'

    screen sensors
    press "Available sensors" "accelerometer"
    press "Accelerometer" "None"

    screen shared_preferences
    press "Set string" "()"
    press "Set number" "()"
    press "Set flag" "()"
    screen shared_preferences
    press "Get string" 'Some("kept")'
    press "Get number" "Some(42)"
    press "Get flag" "Some(true)"
    press "Clear all" "()"
}

check_device_packages() {
    screen audio
    press "New player" "created"
    press "Load tone by path" "Some("
    press "Loop" "()"
    press "Play" "()"
    press "Is playing" "true"
    press "Drop player" "dropped"
    by_hand "the tone is heard"

    screen vibration
    press "Can vibrate" ""
    press "Vibrate" "()"
    by_hand "the vibrations are felt"

    screen location
    press "Service enabled" ""
    press "Distance" "343"
    by_hand "positions"

    screen notifications
    press "Initialize" "()"
    press "Show notification" "()"
    press "Cancel all" "()"
    by_hand "the notification appears and goes"

    screen microphone
    press "Start recording" ""
    press "Is recording" "true"
    press "Stop recording" ""

    screen camera
    press "List cameras" ""
    press "Create camera" "camera"
    press "Start preview" "()"
    press "Dispose camera" "()"
    by_hand "preview, picture, video, torch, release on HOME"

    screen permission_handler
    press "Check camera" "Granted"
    by_hand "request dialogs and settings"

    screen local_auth
    press "Device supported" ""
    by_hand "biometric prompt"

    screen in_app_review
    press "Review available" ""
    by_hand "store pages"

    screen url_launcher
    press "Can launch web link" "true"
    press "Can launch unknown scheme" "false"
    by_hand "the browser opens"

    screen maps
    press "Create map" "created"
    press "Dispose map" "disposed"

    screen video_player
    press "New player" "created"
    by_hand "playback of a chosen video"

    screen webview
    press "Load local page" "loaded"
    press "Dismiss" "()"
    by_hand "page, touch and typing inside it"
}

check_private_packages() {
    if ! is_emulator; then
        current=contacts
        by_hand "emulator with made-up data only"
        current=calendar
        by_hand "emulator with made-up data only"
        return 0
    fi
    grant READ_CONTACTS
    grant READ_CALENDAR
    grant WRITE_CALENDAR
    screen contacts
    press "All contacts" ""
    screen calendar
    press "Calendars" ""
    by_hand "creating, listing and deleting an event"
}

check_other_app_screens() {
    for name in file_selector image_picker maps_launcher media_session share; do
        current=$name
        by_hand "needs another app, a file or a headset (docs/checks.md)"
    done
}

main() {
    local power
    power=$(adb shell dumpsys power)
    if ! grep -q 'mWakefulness=Awake' <<<"$power"; then
        echo "the screen is off: wake and unlock the device first" >&2
        exit 2
    fi
    if [ $# -gt 0 ]; then
        adb install -r "$1" >/dev/null
    fi
    for permission in CAMERA RECORD_AUDIO ACCESS_FINE_LOCATION \
        ACCESS_COARSE_LOCATION POST_NOTIFICATIONS; do
        grant "$permission"
    done

    check_index
    check_text_input
    check_lifecycle
    check_links
    check_accessibility
    check_pickers
    check_native_view
    check_simple_packages
    check_device_packages
    check_private_packages
    check_other_app_screens

    adb shell am force-stop "$ID"
    exit "$failed"
}

main "$@"
