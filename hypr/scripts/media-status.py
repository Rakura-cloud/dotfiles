#!/usr/bin/env python3
# ================================================================
#  Waybar media modules
#
#  media-status.py cover  image#media-cover: path of the album cover
#  media-status.py spacer custom/media-spacer: a blank while a player exists
#  media-status.py bell-spacer custom/bell-spacer: a blank while the bell shows
#  media-status.py toggle click on the cover: pause the playing player, else resume
#                         the one picked here (not whichever playerctl prefers)
#
#  Both hide (print nothing) when no player exists. Hovering the cover
#  opens the controls popup (media-widget.py), clicking it plays / pauses.
# ================================================================

import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from media_common import cover_path, pick_player, playerctl  # noqa: E402


def bell_spacer():
    """A blank while the notification bell is shown (Do not disturb is on)."""
    try:
        dnd = '"dnd":true' in subprocess.run(["hokum", "dnd", "--json"], capture_output=True,
                                              text=True, timeout=2).stdout
    except (OSError, subprocess.SubprocessError):
        dnd = False
    print(json.dumps({"text": " " if dnd else ""}))


def main():
    if "bell-spacer" in sys.argv:
        bell_spacer()
        return
    name, status = pick_player()
    if name is None:
        if "cover" in sys.argv:
            # waybar's image module keeps the old picture on empty output, but
            # hides itself when the path does not exist
            print("/nonexistent")
        else:
            print(json.dumps({"text": "", "class": "none"}))
        return
    if "toggle" in sys.argv:
        playerctl("-p", name, "pause" if status == "Playing" else "play")
        return
    if "spacer" in sys.argv:
        print(json.dumps({"text": " ", "class": "spacer"}))
        return
    if "cover" in sys.argv:
        print(cover_path(playerctl("-p", name, "metadata", "mpris:artUrl")) or "")
        return


if __name__ == "__main__":
    main()
