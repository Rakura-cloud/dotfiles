#!/usr/bin/env bash
# ================================================================
#  Lock screen (SUPER + L, hypridle, power menu)
#
#  Runs hyprlock with the clock, date and password field only on the
#  display you are using (the focused one); every other display stays
#  plain black. Builds the config from hyprlock.conf each time, since
#  hyprlock needs fixed display names.
# ================================================================

pidof -q hyprlock && exit 0

CONF="$HOME/.config/hypr/hyprlock.conf"
OUT="$XDG_RUNTIME_DIR/hyprlock.conf"

mapfile -t mons < <(hyprctl -j monitors | python3 -c '
import json, sys
mons = json.load(sys.stdin)
main = next((m for m in mons if m["focused"]), mons[0])
print(main["name"])
for m in mons:
    if m is not main:
        print(m["name"])')

main=${mons[0]}
{
    # "monitor =" with no name means every display: pin it to the main one
    sed "s/^\([[:space:]]*monitor =\)[[:space:]]*$/\1 $main/" "$CONF"
    for other in "${mons[@]:1}"; do
        printf '\nbackground {\n    monitor = %s\n    color = rgb(0, 0, 0)\n}\n' "$other"
    done
} > "$OUT"

exec hyprlock -c "$OUT"
