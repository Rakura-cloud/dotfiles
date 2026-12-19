#!/usr/bin/env bash
# ================================================================
#  Hyprlock status line: battery and Wi-Fi, e.g. "󰖩 Sonic_5G   󰁹 99%"
#  On AC the battery says so in words: "󰂄 67% charging" while charging,
#  "󰂄 100% plugged in" when full / not charging
#  Agent mode (SUPER + SHIFT + U) adds a robot in front: "󰚩   󰖩 ..."
# ================================================================

ssid=$(nmcli -t -f active,ssid dev wifi 2>/dev/null | sed -n 's/^yes://p' | head -1)
if [[ -n $ssid ]]; then out="󰖩 $ssid"
else out="󰖪 offline"
fi

if [[ -r /sys/class/power_supply/BAT0/capacity ]]; then
    cap=$(< /sys/class/power_supply/BAT0/capacity)
    (( cap > 100 )) && cap=100   # this battery reports up to 130
    status=$(< /sys/class/power_supply/BAT0/status)
    ac=0
    for f in /sys/class/power_supply/A*/online; do [[ -r $f && $(< "$f") == 1 ]] && ac=1; done
    note=""
    if [[ $status == Charging ]]; then icon="󰂄"; note=" charging"
    elif (( ac )); then icon="󰂄"; note=" plugged in"
    elif (( cap >= 80 )); then icon="󰁹"
    elif (( cap >= 50 )); then icon="󰂀"
    elif (( cap >= 20 )); then icon="󰁻"
    else icon="󰂃"
    fi
    out+="   $icon $cap%$note"
fi

"$HOME/.config/hypr/scripts/agent-mode.sh" status >/dev/null && out="󰚩   $out"

echo "$out"
