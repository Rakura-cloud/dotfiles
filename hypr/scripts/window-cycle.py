#!/usr/bin/env python3
# ================================================================
#  SUPER + TAB / SUPER + SHIFT + TAB: cycle focus through the windows
#
#  Usage: window-cycle.py next|prev
#  - floating windows are raised above the others
#  - a tiled window is drawn below floating ones, so when focus lands on
#    one while floating windows are open it is maximized (kept below the
#    bar) to bring it on top; the maximize is undone on the next cycle
# ================================================================

import json
import os
import subprocess
import sys

STATE = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "window-cycle.addr")


def hypr(*args):
    return subprocess.run(["hyprctl", *args], capture_output=True, text=True).stdout


def clients():
    try:
        return json.loads(hypr("-j", "clients"))
    except ValueError:
        return []


def maximize(address, on):
    action = "set" if on else "unset"
    hypr("dispatch", f'hl.dsp.window.fullscreen({{ mode = "maximized", action = "{action}", '
                     f'window = "address:{address}" }})')


def main():
    forward = sys.argv[1] != "prev"

    # undo the maximize from the previous cycle
    try:
        old = open(STATE).read().strip()
        os.remove(STATE)
    except OSError:
        old = ""
    if old and any(c["address"] == old and c["fullscreen"] == 1 for c in clients()):
        maximize(old, False)

    hypr("dispatch", f"hl.dsp.window.cycle_next({{ next = {'true' if forward else 'false'} }})")

    try:
        active = json.loads(hypr("-j", "activewindow"))
    except ValueError:
        return
    if active.get("floating"):
        hypr("dispatch", 'hl.dsp.window.alter_zorder({ mode = "top" })')
    else:
        ws = active["workspace"]["id"]
        if any(c["floating"] and c["mapped"] and not c["hidden"] and c["workspace"]["id"] == ws
               for c in clients()):
            maximize(active["address"], True)
            with open(STATE, "w") as f:
                f.write(active["address"])



if __name__ == "__main__":
    main()
