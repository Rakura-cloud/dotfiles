#!/usr/bin/env bash
# ================================================================
#  Window button in waybar (hover the window title) and SUPER + W
#
#  Tiled window  -> floats as a smaller window (60% x 70% of the
#                   monitor), centered
#  Floating      -> tiles again
#
#  A plain float toggle gives the window its own size (about half
#  the screen wide and nearly full height), which is often bigger
#  than the tiled window was.
# ================================================================

read -r floating w h < <(hyprctl -j activewindow | python3 -c '
import json, subprocess, sys
win = json.load(sys.stdin)
mon = next(m for m in json.loads(subprocess.check_output(["hyprctl", "-j", "monitors"])) if m["id"] == win["monitor"])
print("true" if win["floating"] else "false",
      round(mon["width"] / mon["scale"] * 0.6), round(mon["height"] / mon["scale"] * 0.7))')

if [[ $floating == true ]]; then
    hyprctl dispatch 'hl.dsp.window.float({ action = "disable" })'
else
    hyprctl dispatch 'hl.dsp.window.float({ action = "enable" })'
    hyprctl dispatch "hl.dsp.window.resize({ x = $w, y = $h })"
    hyprctl dispatch 'hl.dsp.window.center()'
fi >/dev/null
