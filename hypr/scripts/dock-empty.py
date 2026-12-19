#!/usr/bin/env python3
# ================================================================
#  Keep the dock visible while no window sits where the dock is
#
#  nwg-dock-hyprland runs in auto-hide mode (-d); this listens to
#  Hyprland's event socket and sends the dock "show" when no window on
#  the focused workspace overlaps the dock area (bottom centre of the
#  monitor), "hide" when one does.
#  While SUPER is held (SIGUSR2 ... SIGUSR1) it leaves the dock alone.
#  Started from autostart.lua.
# ================================================================

import json
import os
import signal
import socket
import subprocess
import time

SHOW, HIDE = 36, 37  # SIGRTMIN+2 / SIGRTMIN+3, see nwg-dock-hyprland -h

# events that can change whether the focused workspace is empty
EVENTS = (
    "workspace", "workspacev2", "focusedmon", "focusedmonv2",
    "openwindow", "closewindow", "movewindow", "movewindowv2",
    "activespecial", "activespecialv2", "changefloatingmode",
)


HELD_MAX = 10  # seconds SUPER counts as held at most

# approximate dock area, in logical px: a strip at the bottom edge, centred
DOCK_HEIGHT = 52  # dock is 44 px tall plus a 6 px bottom margin
DOCK_WIDTH = 260


def workspace_empty():
    """True when no window on the focused workspace overlaps the dock area."""
    try:
        mons = json.loads(subprocess.check_output(["hyprctl", "-j", "monitors"]))
        clients = json.loads(subprocess.check_output(["hyprctl", "-j", "clients"]))
    except (subprocess.CalledProcessError, json.JSONDecodeError):
        return None
    mon = next((m for m in mons if m.get("focused")), None)
    if mon is None:
        return None
    ws = mon["specialWorkspace"].get("id") or mon["activeWorkspace"]["id"]
    scale = mon.get("scale", 1) or 1
    mx, my = mon["x"], mon["y"]
    mw, mh = mon["width"] / scale, mon["height"] / scale
    left, right = mx + (mw - DOCK_WIDTH) / 2, mx + (mw + DOCK_WIDTH) / 2
    top = my + mh - DOCK_HEIGHT
    for c in clients:
        if c["workspace"]["id"] != ws or not c["mapped"] or c["hidden"]:
            continue
        x, y = c["at"]
        w, h = c["size"]
        if x < right and x + w > left and y + h > top and y < my + mh:
            return False
    return True


def dock_visible():
    try:
        layers = json.loads(subprocess.check_output(["hyprctl", "-j", "layers"]))
    except (subprocess.CalledProcessError, json.JSONDecodeError):
        return True
    return any(
        layer["namespace"] == "nwg-dock"
        for monitor in layers.values()
        for level in monitor["levels"].values()
        for layer in level
    )


def signal_dock(sig):
    subprocess.run(["pkill", f"-{sig}", "-x", "nwg-dock-hyprla"], check=False)


PIDFILE = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "dock-empty.pid")


def main():
    with open(PIDFILE, "w") as f:
        f.write(str(os.getpid()))
    path = os.path.join(
        os.environ["XDG_RUNTIME_DIR"], "hypr",
        os.environ["HYPRLAND_INSTANCE_SIGNATURE"], ".socket2.sock",
    )

    # always resend: the dock also hides itself when the pointer leaves it
    held = False  # SUPER is down: the user asked to see the dock, leave it alone
    held_since = 0.0

    def update():
        if held:
            return
        empty = workspace_empty()
        if empty is not None:
            signal_dock(SHOW if empty else HIDE)

    # SIGUSR2 (SUPER pressed) pauses updates, SIGUSR1 (SUPER released) resumes
    # them and puts the dock back to what the workspace wants
    def hold(is_held):
        def handler(*_):
            nonlocal held, held_since
            held = is_held
            held_since = time.time()
            update()
        return handler

    signal.signal(signal.SIGUSR2, hold(True))
    signal.signal(signal.SIGUSR1, hold(False))

    # the dock may still be starting at login, so retry the first update
    for _ in range(20):
        if subprocess.run(["pgrep", "-x", "nwg-dock-hyprla"], capture_output=True).returncode == 0:
            break
        time.sleep(0.5)
    time.sleep(0.5)
    update()

    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as sock:
        sock.connect(path)
        # wake up every second to bring the dock back if it hid itself
        # (pointer left it) while the workspace is still empty
        sock.settimeout(1)
        buf = b""
        while True:
            try:
                data = sock.recv(4096)
            except socket.timeout:
                # failsafe: a missed SUPER release (e.g. SUPER + TAB) must not leave it stuck
                if held and time.time() - held_since > HELD_MAX:
                    held = False
                    update()
                if not held and workspace_empty() and not dock_visible():
                    signal_dock(SHOW)
                continue
            if not data:
                break
            buf += data
            *lines, buf = buf.split(b"\n")
            if any(line.split(b">>", 1)[0].decode() in EVENTS for line in lines):
                update()


if __name__ == "__main__":
    main()
