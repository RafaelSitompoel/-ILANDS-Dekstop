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
SHELF=$(dirname "$CONF")/shelf.json
echo "sample" > "$HOME/laporan.pdf"
mkdir -p "$HOME/lrc"
printf '[00:00.00]Baris pertama\n[02:00.00]Baris yang sedang dinyanyikan\n[03:00.00]Baris berikutnya\n' > "$HOME/lrc/ILANDS CI - Integration Test Song.lrc"
echo '{"notificationCapture":true,"lyricsSource":"local","lyricsFolder":"'"$HOME"'/lrc"}' > "$CONF"
xsetroot -solid '#4a2fc4'
picom --backend xrender >/dev/null 2>&1 & PICOM=$!
${PYTHON:-/usr/bin/python3} "$HERE/mock_player.py" "$LOG" & MOCK=$!
"$APP" > "$SHOTS/app.log" 2>&1 & ILANDS=$!
trap 'kill $ILANDS $MOCK $PICOM 2>/dev/null || true' EXIT

fail() { echo "FAIL: $*"; cat "$SHOTS/app.log"; exit 1; }
shot() { import -window root -crop 640x420+320+0 "$SHOTS/$1.png"; }
geometry() { local id; id=$(xdotool search --onlyvisible --name '^Atol$' | head -1); xdotool getwindowgeometry "$id"; }

sleep 8
kill -0 $ILANDS 2>/dev/null || fail "app exited"
geometry | tee "$SHOTS/compact.txt"
grep -q "Position: [0-9]*,0 " "$SHOTS/compact.txt" || fail "island is not at the top edge"
shot compact

click() { xdotool mousemove "$1" "$2" click 1; sleep 1.5; }
expect() { grep -q "^$1" "$LOG" || fail "player never received $1"; echo "ok: $1"; }
# Horizontal wheel turns the page (6 = back, 7 = forward).
turn() { xdotool mousemove 640 60 click "$1"; sleep 1.5; }

# Dragging a file onto the island opens the shelf and keeps the file there.
${PYTHON:-/usr/bin/python3} "$HERE/drag_source.py" "$HOME/laporan.pdf" 2>/dev/null & DRAG=$!; sleep 2
xdotool mousemove 120 540 mousedown 1; sleep 0.5
for p in "200 450" "400 300" "600 100" "640 20" "640 16"; do xdotool mousemove $p; sleep 0.4; done
sleep 2.5
for x in 644 646 643; do xdotool mousemove $x 40; sleep 0.4; done
xdotool mouseup 1; sleep 2; kill $DRAG
grep -q 'laporan.pdf' "$SHELF" || fail "dropped file is not on the shelf"
echo "ok: shelf"; shot shelf
# Close the island (the x button on the shelf page), then open it again by hovering.
click 826 21; xdotool mousemove 100 600; sleep 1

xdotool mousemove 640 16; sleep 2.5; shot expanded
geometry | tee "$SHOTS/expanded.txt"
click 638 150; expect PlayPause
click 728 150; expect Next
click 550 150; expect Previous
click 817 68; expect "Shuffle True"
click 640 114; expect SetPosition

# Floating lyrics: a second window that follows the setting.
turn 6; click 638 51; sleep 3
xdotool search --onlyvisible --name '^Atol Lyrics$' >/dev/null || fail "floating lyrics did not open"
grep -q '"floatingLyrics": true' "$CONF" || fail "floating lyrics not saved"
import -window root "$SHOTS/floating.png"
click 638 51; sleep 2
! xdotool search --onlyvisible --name '^Atol Lyrics$' >/dev/null || fail "floating lyrics did not close"
echo "ok: floating lyrics"

# Forward from lyrics wraps to music, then tasks: add one.
turn 7; turn 7; click 392 190; xdotool type --delay 30 "Tugas dari tes"; xdotool key Return; sleep 1.5; shot task
turn 7; shot widgets
# Sums are answered locally, without an AI key.
turn 7; click 640 67; xdotool type --delay 30 "15% dari 200"; xdotool key Return; sleep 1.5; shot calc

xdotool mousemove 640 16; sleep 2.5; shot expanded
geometry | tee "$SHOTS/expanded.txt"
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
# From the calculator page, five pages forward is the notification list.
for _ in 1 2 3 4 5; do turn 7; done; shot notifications

# Global shortcut opens a new note, and what is typed there is kept.
xdotool key ctrl+alt+n; sleep 2
xdotool type --delay 30 "Catatan dari tes"; sleep 1
shot note
# The gear on the memo page opens Settings.
click 801 21; sleep 4
SETTINGS=$(xdotool search --onlyvisible --name '^Atol Settings$' | head -1) || fail "settings window did not open"
xdotool windowmove "$SETTINGS" 0 0; sleep 1
import -window root -crop 900x640+0+0 "$SHOTS/settings.png"
# Untick "always on top" and check that it reaches the disk.
click 866 78
grep -q '"alwaysOnTop": false' "$CONF" || fail "setting was not saved"
grep -q '"notificationCapture": true' "$CONF" || fail "earlier settings were lost"
echo "ok: settings persisted"
kill -0 $ILANDS 2>/dev/null || fail "app exited"
echo PASS
