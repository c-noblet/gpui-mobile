#!/usr/bin/env bash
# Runs the scriptable steps of docs/checks.md on the device named by
# ANDROID_SERIAL, one line per check: pass, fail or "by hand".
# Usage: ANDROID_SERIAL=<serial> scripts/phone-check.sh [example.apk] [screen...]
# Without a screen, all of them: scripts/phone-check.sh webview maps
# It does not unlock the device and only touches the example's own id.
set -euo pipefail

: "${ANDROID_SERIAL:?set ANDROID_SERIAL to the device to check}"
export ANDROID_SERIAL

readonly ID=io.github.c_noblet.gpui_pocket.example
readonly ACTIVITY=$ID/io.github.c_noblet.gpui_pocket.GpuiActivity
readonly TRIES=5
readonly SCROLLS=16

failed=0
current=""
# The last dump, while nothing has been done to the screen since: a dump takes
# seconds on a slow phone.
tree=""
height=0

pass() { echo "pass     $current: $1"; }
fail() {
    echo "fail     $current: $1"
    failed=1
}
by_hand() { echo "by hand  $current: $1"; }

# Reads the accessibility tree into $tree, one node per line. A value holding a
# double quote comes as &quot; up to Android 16 and inside single quotes from
# Android 17: both end up as a plain quote.
dump() {
    tree=$(adb exec-out uiautomator dump /dev/tty 2>/dev/null |
        sed 's/></>\n</g; s/&quot;/"/g; s/&amp;/\&/g' || true)
}

# Waits until some node contains the text.
see() {
    for _ in $(seq "$TRIES"); do
        dump
        if grep -qF -- "$1" <<<"$tree"; then
            return 0
        fi
        sleep 1
    done
    tree=""
    return 1
}

expect() {
    local shown=${2:-$1}
    if see "$1"; then pass "$shown"; else fail "$shown"; fi
}

# The bottom edge of the screen's title, under which the page scrolls: a control
# scrolled above it has bounds, but a tap there reaches the header.
page_top() {
    local node
    node=$(grep -m1 -E 'text="[^"]+"' <<<"$tree" || true)
    if [[ $node =~ bounds=\"\[[0-9]+,[0-9]+\]\[[0-9]+,([0-9]+)\]\" ]]; then
        echo "${BASH_REMATCH[1]}"
    else
        echo 0
    fi
}

# swipe <from> <to>, in tenths of the screen. Slow, so that it does not fling.
swipe() {
    adb shell input swipe 300 $((height * $1 / 10)) 300 $((height * $2 / 10)) 800
    tree=""
}

# Taps the node with this label, after scrolling it into the page, under the
# header. A node out of the page has empty bounds, so which way it lies is
# unknown: down first, then up once the page stops moving.
tap() {
    local node x1 y1 x2 y2 top before="" from=7 to=4
    for _ in $(seq "$SCROLLS"); do
        [[ -n $tree ]] || dump
        node=$(grep -m1 -F -- "content-desc=\"$1\"" <<<"$tree" || true)
        if [[ $node =~ bounds=\"\[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\]\" ]]; then
            x1=${BASH_REMATCH[1]} y1=${BASH_REMATCH[2]}
            x2=${BASH_REMATCH[3]} y2=${BASH_REMATCH[4]}
            top=$(page_top)
            if ((y2 > y1 && y1 < top)); then
                swipe 4 6
                continue
            fi
            if ((y2 > y1 && (y1 + y2) / 2 < height * 19 / 20)); then
                adb shell input tap $(((x1 + x2) / 2)) $(((y1 + y2) / 2))
                tree=""
                return 0
            fi
        fi
        if [[ $tree == "$before" ]]; then
            from=4 to=7
        fi
        before=$tree
        swipe "$from" "$to"
    done
    fail "no control labelled $1"
    return 1
}

start() {
    adb shell am start -W -n "$ACTIVITY" -a android.intent.action.VIEW \
        -d "gpui://$1" "${@:2}" >/dev/null
    tree=""
}

# The first dumps after a start come before GPUI has built its tree; a tap then
# would scroll past the control it looks for.
wait_for_tree() {
    for _ in $(seq "$TRIES"); do
        dump
        if grep -q 'content-desc="[^"]' <<<"$tree"; then
            return 0
        fi
        sleep 1
    done
    tree=""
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
    tree=""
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
    tree=""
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
    tap "Message" || return 0
    expect "result: message opened" "button with actions"
    dump
    if grep -F 'content-desc="Message"' <<<"$tree" | grep -q 'long-clickable="true"'; then
        pass "the message is long clickable"
    else
        fail "the message is long clickable"
    fi
    by_hand "TalkBack names and states, long press and actions menu, Tab order, announcements"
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

check_battery() {
    screen battery
    press "Battery level" ""
    press "All battery info" "level"
}

check_clipboard() {
    screen clipboard
    press "Set text" "()"
    press "Get text" 'Some("set by the clipboard screen")'
    press "Has text" "true"
}

check_connectivity() {
    screen connectivity
    press "Check connectivity" ""
}

check_deeplink() {
    screen deeplink
    press "Launch link" 'Some("gpui://deeplink")'
    press "Count new links" "handler set"
    adb shell am start -W -a android.intent.action.VIEW -d gpui://again "$ID" >/dev/null
    tree=""
    press "Links counted" "1"
}

check_device_info() {
    screen device_info
    press "Device info" ""
}

check_network_info() {
    screen network_info
    press "Network info" ""
}

check_package_info() {
    screen package_info
    tap "Package info" && expect "$ID version 1.0.0 build 1" "Package info"
}

check_path_provider() {
    screen path_provider
    press "Documents directory" '"/data'
    press "Cache directory" '"/data'
}

check_sensors() {
    screen sensors
    press "Available sensors" "accelerometer"
    press "Accelerometer" "x "
}

check_shared_preferences() {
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

check_audio() {
    screen audio
    press "New player" "created"
    press "Load tone by path" "Some("
    press "Loop" "()"
    press "Play" "()"
    press "Is playing" "true"
    press "Drop player" "dropped"
    by_hand "the tone is heard"
}

check_vibration() {
    screen vibration
    press "Can vibrate" ""
    press "Vibrate" "()"
    by_hand "the vibrations are felt"
}

check_location() {
    screen location
    press "Service enabled" ""
    press "Distance" "343"
    by_hand "positions"
}

check_notifications() {
    screen notifications
    press "Initialize" "()"
    press "Show notification" "()"
    press "Cancel all" "()"
    by_hand "the notification appears and goes"
}

check_microphone() {
    screen microphone
    press "Start recording" ""
    press "Is recording" "true"
    press "Stop recording" ""
}

check_camera() {
    screen camera
    press "List cameras" ""
    press "Create camera" "camera"
    press "Start preview" "()"
    press "Dispose camera" "()"
    by_hand "preview, picture, video, torch, release on HOME"
}

check_permission_handler() {
    screen permission_handler
    press "Check camera" "Granted"
    by_hand "request dialogs and settings"
}

check_local_auth() {
    screen local_auth
    press "Device supported" ""
    by_hand "biometric prompt"
}

check_in_app_review() {
    screen in_app_review
    press "Review available" ""
    by_hand "store pages"
}

check_url_launcher() {
    screen url_launcher
    press "Can launch web link" "true"
    press "Can launch unknown scheme" "false"
    by_hand "the browser opens"
}

check_maps() {
    screen maps
    press "Create map" "created"
    press "Dispose map" "disposed"
}

check_video_player() {
    screen video_player
    press "New player" "created"
    by_hand "playback of a chosen video"
}

check_webview() {
    screen webview
    press "Load local page" "loaded"
    press "Dismiss" "()"
    by_hand "page, touch and typing inside it"
}

# The screens holding the phone's own data, run on an emulator only.
private_screen() {
    current=$1
    is_emulator && return 0
    by_hand "emulator with made-up data only"
    return 1
}

check_contacts() {
    private_screen contacts || return 0
    grant READ_CONTACTS
    screen contacts
    press "All contacts" ""
}

check_calendar() {
    private_screen calendar || return 0
    grant READ_CALENDAR
    grant WRITE_CALENDAR
    screen calendar
    press "Calendars" ""
    by_hand "creating, listing and deleting an event"
}

other_app_screen() {
    current=$1
    by_hand "needs another app, a file or a headset (docs/checks.md)"
}

readonly SCREENS=(
    index text-input lifecycle links accessibility pickers native-view
    battery clipboard connectivity deeplink device_info network_info package_info
    path_provider sensors shared_preferences
    audio vibration location notifications microphone camera permission_handler
    local_auth in_app_review url_launcher maps video_player webview
    contacts calendar
    file_selector image_picker maps_launcher media_session share
)

run_screen() {
    local check="check_${1//-/_}"
    if declare -F "$check" >/dev/null; then
        "$check"
    else
        other_app_screen "$1"
    fi
}

main() {
    local power apk="" name
    if [[ ${1:-} == *.apk ]]; then
        apk=$1
        shift
    fi
    local screens=("${SCREENS[@]}")
    if [ $# -gt 0 ]; then
        screens=("$@")
    fi
    for name in "${screens[@]}"; do
        if [[ " ${SCREENS[*]} " != *" $name "* ]]; then
            echo "no screen $name; screens: ${SCREENS[*]}" >&2
            exit 2
        fi
    done
    power=$(adb shell dumpsys power)
    if ! grep -q 'mWakefulness=Awake' <<<"$power"; then
        echo "the screen is off: wake and unlock the device first" >&2
        exit 2
    fi
    if [[ -n $apk ]]; then
        adb install -r "$apk" >/dev/null
    fi
    height=$(adb shell wm size | tail -1 | sed 's/.*x//' | tr -d '\r')
    for permission in CAMERA RECORD_AUDIO ACCESS_FINE_LOCATION \
        ACCESS_COARSE_LOCATION POST_NOTIFICATIONS; do
        grant "$permission"
    done

    for name in "${screens[@]}"; do
        run_screen "$name"
    done

    adb shell am force-stop "$ID"
    exit "$failed"
}

main "$@"
