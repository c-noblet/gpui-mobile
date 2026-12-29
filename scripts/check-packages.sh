#!/usr/bin/env bash
# Checks that the crate builds with no Package, with each one alone and with all.
# Usage: scripts/check-packages.sh [target...]   (default: Android and iOS)
set -euo pipefail
cd "$(dirname "$0")/.."

targets=("$@")
if [ ${#targets[@]} -eq 0 ]; then
    targets=(aarch64-linux-android aarch64-apple-ios)
fi

packages=$(sed -n '/^\[features\]/,/^\[lib\]/s/^\([a-z_]*\) *=.*/\1/p' Cargo.toml | grep -v '^default$')

check() {
    echo "== $target: $1"
    shift
    cargo clippy --quiet --target "$target" --no-default-features "$@" -- -D warnings
}

for target in "${targets[@]}"; do
    check "no Package"
    for package in $packages; do
        check "$package" --features "$package"
    done
    check "all Packages" --all-features
done
