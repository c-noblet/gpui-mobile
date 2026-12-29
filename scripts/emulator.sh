#!/usr/bin/env bash
# Starts and stops the headless emulator used for the checks of docs/checks.md.
# Usage: emulator.sh start <api> | stop | serial
# POCKET_SDK is the SDK holding emulator/ and the system images.
# POCKET_MEMORY_MB and POCKET_CORES size the emulator on a machine with little to spare.
set -euo pipefail

readonly SDK=${POCKET_SDK:-$HOME/.cache/pocket-sdk}
readonly PORT=5580
readonly SERIAL=emulator-$PORT
readonly MEMORY_MB=${POCKET_MEMORY_MB:-3072}
readonly CORES=${POCKET_CORES:-4}
readonly BOOT_SECONDS=600
readonly STOP_SECONDS=60

die() {
    echo "emulator.sh: $*" >&2
    exit 1
}

# Every adb call names the emulator: phones may be attached to the same server.
emu_adb() {
    adb -s "$SERIAL" "$@"
}

running() {
    grep -q "^${SERIAL}[[:space:]]" <<<"$(adb devices)"
}

image_of() {
    local dir
    for dir in "$SDK/system-images/android-$1"/*/x86_64; do
        [[ -f $dir/system.img ]] && {
            echo "${dir#"$SDK/"}"
            return 0
        }
    done
    die "no x86_64 system image for API $1 in $SDK"
}

# Writes the two files of an AVD, which avdmanager (Java) would otherwise write.
create_avd() {
    local api=$1 name=$2 image tag
    image=$(image_of "$api")
    tag=$(basename "$(dirname "$image")")
    mkdir -p "$SDK/avd/$name.avd"
    cat >"$SDK/avd/$name.ini" <<EOF
avd.ini.encoding=UTF-8
path=$SDK/avd/$name.avd
target=android-$api
EOF
    cat >"$SDK/avd/$name.avd/config.ini" <<EOF
AvdId=$name
PlayStore.enabled=false
abi.type=x86_64
disk.dataPartition.size=4G
hw.accelerometer=yes
hw.audioInput=yes
hw.camera.back=virtualscene
hw.camera.front=emulated
hw.cpu.arch=x86_64
hw.cpu.ncore=$CORES
hw.fingerprint=yes
hw.gps=yes
hw.keyboard=no
hw.lcd.density=420
hw.lcd.height=2400
hw.lcd.width=1080
hw.mainKeys=no
hw.ramSize=$MEMORY_MB
image.sysdir.1=$image/
tag.id=$tag
EOF
}

start() {
    # Recent images raise -memory to their own minimum; a chosen size goes to QEMU too.
    local qemu=()
    [[ -z ${POCKET_MEMORY_MB:-} ]] || qemu=(-qemu -m "${MEMORY_MB}M")
    local api=${1:?usage: emulator.sh start <api>}
    local name=pocket-$api
    [[ -x $SDK/emulator/emulator ]] || die "no emulator in $SDK"
    if running; then
        die "$SERIAL is already running"
    fi
    [[ -f $SDK/avd/$name.ini ]] || create_avd "$api" "$name"

    ANDROID_SDK_ROOT=$SDK ANDROID_HOME=$SDK ANDROID_AVD_HOME=$SDK/avd \
        nohup "$SDK/emulator/emulator" -avd "$name" -port "$PORT" \
        -no-metrics -no-window -no-audio -no-boot-anim -no-snapshot -memory "$MEMORY_MB" -cores "$CORES" \
        -gpu "${POCKET_GPU:-swiftshader_indirect}" ${qemu[@]+"${qemu[@]}"} \
        >"$SDK/avd/$name.log" 2>&1 &
    wait_for_boot "$!" "$SDK/avd/$name.log"
    echo "$SERIAL"
}

wait_for_boot() {
    local pid=$1 log=$2 booted
    for ((second = 0; second < BOOT_SECONDS; second += 2)); do
        kill -0 "$pid" 2>/dev/null || die "the emulator exited, see $log"
        booted=$(emu_adb shell getprop sys.boot_completed 2>/dev/null | tr -d '\r' || true)
        if [[ $booted == 1 ]]; then
            return 0
        fi
        sleep 2
    done
    die "not booted after $BOOT_SECONDS s, see $log"
}

stop() {
    running || return 0
    emu_adb emu kill >/dev/null
    for ((second = 0; second < STOP_SECONDS; second++)); do
        running || return 0
        sleep 1
    done
    die "$SERIAL is still there"
}

case ${1:-} in
    start) start "${2:-}" ;;
    stop) stop ;;
    serial) echo "$SERIAL" ;;
    *) die "usage: emulator.sh start <api> | stop | serial" ;;
esac
