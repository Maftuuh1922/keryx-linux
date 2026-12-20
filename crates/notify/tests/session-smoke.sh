#!/bin/sh
# Spawns a disposable bus; never clears the real desktop inbox.
set -eu
bin=${1:-target/release/keryx-notify}
run=$(mktemp -d)
trap 'rm -f -- "$run/bus" "$run/session.conf"; rmdir "$run"' EXIT
export XDG_RUNTIME_DIR="$run"
cat >"$run/session.conf" <<CFG
<busconfig>
 <type>session</type><listen>unix:path=$run/bus</listen><auth>EXTERNAL</auth>
 <policy context="default"><allow user="$(id -un)"/><allow own="*"/><allow send_destination="*"/><allow receive_sender="*"/></policy>
</busconfig>
CFG
dbus-run-session --config-file="$run/session.conf" -- sh -eu -c '
b=$1
"$b" & pid=$!
trap "kill $pid 2>/dev/null || :" EXIT
base=org.freedesktop.Notifications
i=org.keryxlinux.Notifications
std(){ gdbus call --session --dest "$base" --object-path /org/freedesktop/Notifications --method "$base.$@"; }
box(){ gdbus call --session --dest "$base" --object-path /org/keryxlinux/Notifications --method "$i.$@"; }
gdbus wait --session --timeout 10 "$base"
std GetServerInformation | grep -q "Keryx"
box GetDnd | grep -q false
monfile=$(mktemp)
stdbuf -oL gdbus monitor --session --dest "$base" --object-path /org/keryxlinux/Notifications > "$monfile" &
mon=$!
trap "kill $pid $mon 2>/dev/null || :; rm -f -- $monfile" EXIT
i_wait=0
until grep -q "owned by" "$monfile"; do i_wait=$((i_wait+1)); [ "$i_wait" -lt 100 ] || { echo "monitor did not start"; exit 1; }; sleep .05; done
box SetDnd true >/dev/null
box GetDnd | grep -q true
std Notify "Test" 0 "" "Deadline" "for session test" "[]" "{}" 0 | grep -q "uint32 1"
box GetRecent | grep -q "Deadline"
sleep .05
grep -q "Changed" "$monfile"
if grep -q "[.]Alert " "$monfile"; then echo "unexpected DND alert"; exit 1; fi
box SetDnd false >/dev/null
std Notify "Test" 1 "" "Replaced" "new body" "[]" "{}" 0 | grep -q "uint32 1"
box GetRecent | grep -q "Replaced"
i_wait=0
until grep -q "[.]Alert " "$monfile"; do i_wait=$((i_wait+1)); [ "$i_wait" -lt 100 ] || { echo "missing alert"; exit 1; }; sleep .05; done
box GetRecent | grep "Deadline" && exit 1
std CloseNotification 1 >/dev/null
box GetRecent | grep "Replaced" && exit 1
std Notify "Test" 0 "" "Short" "" "[]" "{}" 10 >/dev/null
sleep .25
box GetActive 2 | grep "Short" && exit 1
box GetRecent | grep -q "Short"
box ClearHistory >/dev/null
box GetRecent | grep "Short" && exit 1
printf "%s\n" "PASS disposable D-Bus inbox smoke test"
' sh "$bin"
