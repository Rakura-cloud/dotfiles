#!/usr/bin/env python3
# ================================================================
#  Focus or launch the Nth pinned dock app
#
#  Usage: dock-app.py N   (1-based, order of ~/.cache/nwg-dock-pinned)
#  Focuses the app's window if one is open, otherwise launches it.
#  Bound to SUPER + 1..9 in keybindings.lua.
# ================================================================

import configparser
import json
import os
import subprocess
import sys

PINNED = os.path.expanduser("~/.cache/nwg-dock-pinned")
APP_DIRS = [
    os.path.expanduser("~/.local/share/applications"),
    os.path.expanduser("~/.local/share/flatpak/exports/share/applications"),
    "/var/lib/flatpak/exports/share/applications",
    "/usr/share/applications",
]


def find_desktop(app_id):
    for d in APP_DIRS:
        path = os.path.join(d, app_id + ".desktop")
        if os.path.exists(path):
            return path
    return None


def wm_class(path):
    cp = configparser.RawConfigParser(strict=False)
    cp.optionxform = str
    try:
        cp.read(path)
        return cp.get("Desktop Entry", "StartupWMClass", fallback=None)
    except configparser.Error:
        return None


def main():
    n = int(sys.argv[1])
    with open(PINNED) as f:
        apps = [line.strip() for line in f if line.strip()]
    if not 1 <= n <= len(apps):
        return
    app_id = apps[n - 1]
    desktop = find_desktop(app_id)
    names = {app_id.lower()}
    if desktop and (wc := wm_class(desktop)):
        names.add(wc.lower())

    clients = json.loads(subprocess.check_output(["hyprctl", "-j", "clients"]))
    for c in clients:
        if c["mapped"] and c["class"].lower() in names:
            subprocess.run(["hyprctl", "dispatch", f'hl.dsp.focus({{ window = "address:{c["address"]}" }})'])
            return
    if desktop:
        subprocess.Popen(["gio", "launch", desktop], start_new_session=True)


if __name__ == "__main__":
    main()
