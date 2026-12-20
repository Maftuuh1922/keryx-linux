#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
bin=${CARGO_TARGET_DIR:-target}/release
base=desktop/archiso/overlay
"$bin/keryx-metrics" --panel | grep -Ex 'CPU ([0-9]{1,3}%|—)  RAM ([0-9]{1,3}%|—)'
"$bin/keryx-shell" --history --check >/dev/null
grep -q 'Mod+I .*"--settings"' "$base/etc/skel/.config/niri/config.kdl"
test -s "$base/usr/share/keryx/icons/wordmark.svg"
niri validate -c "$base/etc/skel/.config/niri/config.kdl"
bash crates/notify/tests/session-smoke.sh "$bin/keryx-notify"
