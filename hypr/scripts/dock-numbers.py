#!/usr/bin/env python3
# ================================================================
#  Number badges above the pinned dock icons (SUPER + 1..9 targets)
#
#  Usage: dock-numbers.py run     resident daemon, started from autostart.lua
#         dock-numbers.py show    badges on (SIGUSR1 to the daemon)
#         dock-numbers.py hide    badges off (SIGUSR2)
#  keybindings.lua signals the daemon directly while SUPER is held. The
#  slot positions are derived from the dock's layer geometry, so they
#  are approximate.
# ================================================================

import json
import os
import signal
import subprocess
import sys
import time
import traceback

import cairo
import gi

gi.require_version("Gdk", "3.0")
gi.require_version("Gtk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gdk, GLib, Gtk, GtkLayerShell  # noqa: E402

PIDFILE = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "dock-numbers.pid")
PINNED = os.path.expanduser("~/.cache/nwg-dock-pinned")
COLORS = os.path.expanduser("~/.config/nwg-dock-hyprland/colors.css")
DOCK_PAD = 4  # border + box padding on each side of the dock, px
BADGE_H = 18
HELD_MAX = 10  # seconds the badges stay at most


def dock_layer():
    """(monitor info, dock layer dict) once the dock is on screen, else None."""
    try:
        layers = json.loads(subprocess.check_output(["hyprctl", "-j", "layers"]))
    except (subprocess.CalledProcessError, json.JSONDecodeError):
        return None
    for mon, v in layers.items():
        for level in v["levels"].values():
            for layer in level:
                if layer["namespace"] == "nwg-dock":
                    return mon, layer
    return None


def item_count(pinned):
    """Dock slots: pinned apps plus running apps that are not pinned."""
    try:
        clients = json.loads(subprocess.check_output(["hyprctl", "-j", "clients"]))
    except (subprocess.CalledProcessError, json.JSONDecodeError):
        return len(pinned)
    known = {p.lower() for p in pinned}
    extra = {c["class"].lower() for c in clients if c["mapped"] and c["class"]} - known
    return len(pinned) + len(extra)


def run():
    with open(PIDFILE, "w") as f:
        f.write(str(os.getpid()))

    style = """
    window { background: transparent; }
    label {
        background: alpha(@bg, 0.9);
        color: @fg;
        border: 1px solid alpha(@fg, 0.25);
        border-radius: 6px;
        font-weight: bold;
        font-size: 11px;
        margin: 0 6px;
    }
    """

    def load_css():
        # colors.css is switched by the light/dark toggle, so reload per show
        try:
            colors = open(COLORS).read()
        except OSError:
            colors = "@define-color fg #ffffff; @define-color bg #000000;"
        provider = Gtk.CssProvider()
        provider.load_from_data((colors + style).encode())
        Gtk.StyleContext.add_provider_for_screen(
            Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_USER)

    layer_cache = {}
    state = {"win": None}

    def hide(*_):
        if state.get("timer"):
            GLib.source_remove(state["timer"])
            state["timer"] = None
        if state["win"]:
            state["win"].destroy()
            state["win"] = None
        return True

    def show(*_):
        try:
            _show()
        except Exception:
            traceback.print_exc()
        return True

    def _show():
        hide()
        load_css()
        with open(PINNED) as f:
            pinned = [l.strip() for l in f if l.strip()][:9]
        found = dock_layer()
        for _ in range(10):  # the dock may not be mapped yet
            if found:
                break
            time.sleep(0.02)
            found = dock_layer()
        if found:
            layer_cache["found"] = found
        found = found or layer_cache.get("found")
        if not found:
            return True
        mon_name, layer = found

        total = max(item_count(pinned), 1)
        slot = (layer["w"] - 2 * DOCK_PAD) / total
        mons = json.loads(subprocess.check_output(["hyprctl", "-j", "monitors"]))
        mon = next(m for m in mons if m["name"] == mon_name)
        mon_h = mon["height"] / (mon.get("scale") or 1)

        win = Gtk.Window()
        GtkLayerShell.init_for_window(win)
        GtkLayerShell.set_namespace(win, "dock-numbers")
        GtkLayerShell.set_layer(win, GtkLayerShell.Layer.OVERLAY)
        GtkLayerShell.set_anchor(win, GtkLayerShell.Edge.LEFT, True)
        GtkLayerShell.set_anchor(win, GtkLayerShell.Edge.BOTTOM, True)
        GtkLayerShell.set_margin(win, GtkLayerShell.Edge.LEFT, int(layer["x"] + DOCK_PAD))
        GtkLayerShell.set_margin(win, GtkLayerShell.Edge.BOTTOM, int(mon_h - layer["y"] + 2))
        win.set_default_size(int(slot * len(pinned)), BADGE_H)
        win.set_app_paintable(True)
        win.connect("realize", lambda w: w.get_window().input_shape_combine_region(cairo.Region(), 0, 0))
        box = Gtk.Box(homogeneous=True)
        for i in range(len(pinned)):
            label = Gtk.Label(label=str(i + 1))
            label.set_size_request(int(slot), BADGE_H)
            box.pack_start(label, False, False, 0)
        win.add(box)
        win.show_all()
        state["win"] = win

        def expire():
            state["timer"] = None
            hide()
            return False

        # failsafe: a missed SUPER release (e.g. SUPER + TAB) must not leave it stuck
        state["timer"] = GLib.timeout_add_seconds(HELD_MAX, expire)
        return True

    # plain signal handlers hand over to the main loop; GLibUnix sources
    # left the layer surface unable to commit
    def later(fn):
        return lambda *_: GLib.idle_add(lambda: fn() and False)

    signal.signal(signal.SIGUSR1, later(show))
    signal.signal(signal.SIGUSR2, later(hide))
    signal.signal(signal.SIGTERM, lambda *_: Gtk.main_quit())
    GLib.timeout_add(200, lambda: True)  # wakes the loop so Python sees signals
    try:
        Gtk.main()
    finally:
        if os.path.exists(PIDFILE):
            os.remove(PIDFILE)


def signal_daemon(sig):
    try:
        os.kill(int(open(PIDFILE).read()), sig)
    except (OSError, ValueError):
        pass


if __name__ == "__main__":
    cmd = sys.argv[1]
    if cmd == "run":
        run()
    else:
        signal_daemon({"show": signal.SIGUSR1, "hide": signal.SIGUSR2}[cmd])
