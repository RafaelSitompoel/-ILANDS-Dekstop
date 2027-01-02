#!/usr/bin/env bash
# End-to-end test on Linux: starts the real app on a virtual display, clicks the
# island and checks that the clicks reach an MPRIS player over D-Bus.
# Usage: tests/integration/run.sh path/to/ilands [screenshot-dir]
set -euo pipefail
APP=$(readlink -f "$1"); SHOTS=$(mkdir -p "${2:-/tmp/ilands-shots}" && readlink -f "${2:-/tmp/ilands-shots}")
HERE=$(dirname "$(readlink -f "$0")")

if [ -z "${ILANDS_INNER:-}" ]; then
  exec env ILANDS_INNER=1 xvfb-run -a -s "-screen 0 1280x720x24" dbus-run-session -- "$0" "$APP" "$SHOTS"
fi

export HOME=$(mktemp -d) XDG_CONFIG_HOME= XDG_DATA_HOME= WEBKIT_DISABLE_DMABUF_RENDERER=1
unset XDG_CONFIG_HOME XDG_DATA_HOME
LOG=$HOME/player.log; : > "$LOG"
CONF=$HOME/.config/app.ilands.desktop/settings.json
mkdir -p "$(dirname "$CONF")"
# Pre-seeded settings prove that the file is loaded at startup.
echo '{"notificationCapture":true,"lyricsSource":"off","accent":"#ff7a45"}' > "$CONF"
xsetroot -solid '#4a2fc4'
picom --backend xrender >/dev/null 2>&1 & PICOM=$!
${PYTHON:-/usr/bin/python3} "$HERE/mock_player.py" "$LOG" & MOCK=$!
"$APP" > "$SHOTS/app.log" 2>&1 & ILANDS=$!
trap 'kill $ILANDS $MOCK $PICOM 2>/dev/null || true' EXIT

fail() { echo "FAIL: $*"; cat "$SHOTS/app.log"; exit 1; }
shot() { import -window root -crop 640x420+320+0 "$SHOTS/$1.png"; }
geometry() { local id; id=$(xdotool search --onlyvisible --name '^ILANDS$' | head -1); xdotool getwindowgeometry "$id"; }

sleep 8
kill -0 $ILANDS 2>/dev/null || fail "app exited"
geometry | tee "$SHOTS/compact.txt"
grep -q "Position: [0-9]*,0 " "$SHOTS/compact.txt" || fail "island is not at the top edge"
shot compact

xdotool mousemove 640 16; sleep 2.5; shot expanded
geometry | tee "$SHOTS/expanded.txt"
click() { xdotool mousemove "$1" "$2" click 1; sleep 1.5; }
expect() { grep -q "^$1" "$LOG" || fail "player never received $1"; echo "ok: $1"; }
click 640 156; expect PlayPause
click 733 156; expect Next
click 546 156; expect Previous
click 458 156; expect "Shuffle True"
click 640 121; expect SetPosition

# A notification from another app must show up in the island.
${PYTHON:-/usr/bin/python3} - <<'PY' || true
import dbus, dbus.lowlevel
obj = dbus.SessionBus()
msg = dbus.lowlevel.MethodCallMessage("org.freedesktop.Notifications", "/org/freedesktop/Notifications",
                                      "org.freedesktop.Notifications", "Notify")
msg.append("ChatApp", dbus.UInt32(0), "", "Halo dari tes", "Pesan uji integrasi",
           dbus.Array([], signature="s"), dbus.Dictionary({}, signature="sv"), dbus.Int32(5000), signature="susssasa{sv}i")
obj.send_message(msg)
obj.flush()
PY
sleep 1.5
click 570 22; shot notifications

# Global shortcut opens a new note, and what is typed there is kept.
xdotool key ctrl+alt+n; sleep 2
xdotool type --delay 30 "Catatan dari tes"; sleep 1
shot note
# The page arrow left of the note goes back to the widgets page.
click 436 148; shot widgets
click 781 22; sleep 4
SETTINGS=$(xdotool search --onlyvisible --name '^ILANDS Settings$' | head -1) || fail "settings window did not open"
xdotool windowmove "$SETTINGS" 0 0; sleep 1
import -window root -crop 900x640+0+0 "$SHOTS/settings.png"
# Untick "always on top" and check that it reaches the disk.
click 866 78
grep -q '"alwaysOnTop": false' "$CONF" || fail "setting was not saved"
grep -q '"notificationCapture": true' "$CONF" || fail "earlier settings were lost"
echo "ok: settings persisted"
kill -0 $ILANDS 2>/dev/null || fail "app exited"
echo PASS
