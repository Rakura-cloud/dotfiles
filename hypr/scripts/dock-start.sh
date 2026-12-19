#!/usr/bin/env bash
# ================================================================
#  Start the dock at login (autostart.lua, programs.dock)
#
#  At boot the dock sometimes exits right away. If it dies within 15 s,
#  start it again (up to 8 tries); its output goes to
#  ~/.cache/nwg-dock.log, so the next failure explains itself.
#  A dock that ran longer and then ends (theme-toggle.sh restarts it on
#  its own) is not restarted from here.
# ================================================================

LOG="$HOME/.cache/nwg-dock.log"

for try in {1..8}; do
    start=$SECONDS
    echo "$(date +%T) start $try (WAYLAND_DISPLAY=$WAYLAND_DISPLAY)" >> "$LOG"
    nwg-dock-hyprland -d -i 20 -mb 6 -nolauncher >> "$LOG" 2>&1
    echo "$(date +%T) dock exited with $? after $(( SECONDS - start )) s" >> "$LOG"
    (( SECONDS - start >= 15 )) && exit 0
    sleep 2
done
