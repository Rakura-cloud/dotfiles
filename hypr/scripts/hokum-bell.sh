#!/bin/sh
# Waybar custom/notification: turns `hokum dnd --watch --json` into Waybar JSON.
# Hokum keeps no history, so the bell only shows (crossed) while Do not disturb is on.
hokum dnd --watch --json | while read -r line; do
    case "$line" in
        *true*) echo '{"alt":"dnd-notification","text":""}' ;;
        *)      echo '{"alt":"none","text":""}' ;;
    esac
done
