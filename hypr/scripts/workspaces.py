#!/usr/bin/env python3
# ================================================================
#  Workspace buttons for waybar (custom/ws#w1 .. w10 in config.jsonc)
#
#  waybar's own hyprland/workspaces module switches with the old
#  "dispatch workspace N" command, which Hyprland refuses with a Lua
#  config, so clicks did nothing. These buttons run
#  hl.dsp.focus({ workspace = N }) instead.
#
#  workspaces.py watch    background: follows Hyprland's events, keeps
#                         the state file up to date and signals waybar
#                         (started from autostart.lua, one instance)
#  workspaces.py show N   module output for button N (JSON), empty
#                         while hidden: 1-5 always show, higher ones
#                         only while they have windows or are active
# ================================================================

import fcntl
import json
import os
import select
import socket
import subprocess
import sys

RUNTIME = os.environ["XDG_RUNTIME_DIR"]
STATE = os.path.join(RUNTIME, "waybar-workspaces.json")
SIGNAL = 9  # "signal" of the custom/ws modules
ALWAYS = 5
EVENTS = ("workspace", "createworkspace", "destroyworkspace", "openwindow",
          "closewindow", "movewindow", "focusedmon", "moveworkspace", "monitoradded",
          "monitorremoved")


def hyprctl(*args):
    return json.loads(subprocess.check_output(["hyprctl", "-j", *args]))


def read_state():
    active = 1
    for m in hyprctl("monitors"):
        if m["focused"]:
            active = m["activeWorkspace"]["id"]
    used = sorted(w["id"] for w in hyprctl("workspaces") if w["id"] > 0 and w["windows"] > 0)
    return {"active": active, "used": used}


def write_state(state):
    tmp = STATE + ".tmp"
    with open(tmp, "w") as f:
        json.dump(state, f)
    os.replace(tmp, STATE)


def watch():
    lock = open(os.path.join(RUNTIME, "waybar-workspaces.lock"), "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        return  # already running

    sig = os.environ["HYPRLAND_INSTANCE_SIGNATURE"]
    sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    sock.connect(os.path.join(RUNTIME, "hypr", sig, ".socket2.sock"))

    last = None
    buf = b""
    while True:
        state = read_state()
        if state != last:
            last = state
            write_state(state)
            subprocess.run(["pkill", f"-RTMIN+{SIGNAL}", "-x", "waybar"])
        # wait for a relevant event, then let a burst of them finish
        relevant = False
        while not relevant:
            data = sock.recv(4096)
            if not data:
                return  # Hyprland is gone
            buf += data
            *lines, buf = buf.split(b"\n")
            relevant = any(l.split(b">>")[0].decode(errors="replace").removesuffix("v2") in EVENTS
                           for l in lines)
        while select.select([sock], [], [], 0.03)[0]:
            data = sock.recv(4096)
            if not data:
                return
            buf += data
            *_, buf = buf.split(b"\n")


def show(n):
    try:
        with open(STATE) as f:
            state = json.load(f)
    except (OSError, ValueError):
        state = read_state()
    if n == state["active"]:
        cls = "active"
    elif n in state["used"]:
        cls = "used"
    elif n <= ALWAYS:
        cls = "empty"
    else:
        print(json.dumps({"text": "", "class": "hidden"}))
        return
    print(json.dumps({"text": str(n), "class": cls}))


if __name__ == "__main__":
    if sys.argv[1:2] == ["watch"]:
        watch()
    elif sys.argv[1:2] == ["show"] and len(sys.argv) == 3:
        show(int(sys.argv[2]))
    else:
        sys.exit(f"usage: {sys.argv[0]} watch | show N")
