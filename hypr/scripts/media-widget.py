#!/usr/bin/env python3
# ================================================================
#  Media controls popup, opened from the waybar media module
#
#  Resident; started from autostart.lua. Polls the pointer and opens a
#  card under the bar while it hovers the media modules (left of the
#  clock) or the card itself; closes shortly after it leaves: app, cover, title, artist, seek bar with times,
#  prev / play-pause / next. It closes by itself when the player goes
#  away. Colours come from the dock's colors.css,
#  so the light/dark toggle applies.
# ================================================================

import json
import os
import re
import subprocess
import sys

import gi

gi.require_version("Gdk", "3.0")
gi.require_version("GdkPixbuf", "2.0")
gi.require_version("Gtk", "3.0")
gi.require_version("GtkLayerShell", "0.1")
from gi.repository import Gdk, GdkPixbuf, GLib, Gtk, GtkLayerShell  # noqa: E402

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from media_common import app_name, clock, cover_path, focus_app, pick_player, playerctl  # noqa: E402

COLORS = os.path.expanduser("~/.config/nwg-dock-hyprland/colors.css")
PIDFILE = os.path.join(os.environ.get("XDG_RUNTIME_DIR", "/tmp"), "media-widget.pid")
MARGIN_TOP = 2  # gap below waybar (its exclusive zone is added by the compositor)
BAR_H = 30
# hover area of the media modules: pixels left of the screen centre (far, near)
TRIGGER = (125, 60)
ART = 56
CARD_W = 290

STYLE = """
window { background: transparent; }
#card {
    background: @card;
    border: 1px solid alpha(@fg, 0.15);
    border-radius: 14px;
    padding: 10px 12px;
}
#art { border-radius: 8px; }
#app { color: alpha(@fg, 0.55); font-size: 10px; letter-spacing: 1px; }
#title { color: @fg; font-weight: bold; font-size: 13px; }
#artist { color: alpha(@fg, 0.65); font-size: 11px; }
#time { color: alpha(@fg, 0.6); font-size: 10px; }
scale trough { background: alpha(@fg, 0.15); min-height: 4px; border-radius: 2px; border: none; }
scale highlight { background: @fg; border-radius: 2px; border: none; }
scale slider { min-width: 0; min-height: 0; background: none; border: none; box-shadow: none; }
button {
    background: none; border: none; box-shadow: none; color: @fg;
    padding: 2px 12px; min-width: 0; min-height: 0; border-radius: 10px;
    font-size: 16px;
}
button:hover { background: alpha(@fg, 0.12); }
#play { font-size: 19px; }
#goto { font-size: 13px; padding: 0 6px; color: alpha(@fg, 0.7); }
#goto:hover { color: @fg; }
"""




def playerctl_hypr(what):
    return subprocess.run(["hyprctl", "-j", what], capture_output=True, text=True,
                          timeout=2).stdout








def main():
    colors = "@define-color fg #ffffff; @define-color bg #0d0d0d;"
    try:
        colors = open(COLORS).read()
    except OSError:
        pass
    # the dock's @bg is translucent; the card should be solid
    m = re.search(r"@define-color bg rgba?\(\s*(\d+),\s*(\d+),\s*(\d+)", colors)
    solid = f"rgb({m.group(1)}, {m.group(2)}, {m.group(3)})" if m else "#0d0d0d"
    provider = Gtk.CssProvider()
    provider.load_from_data((colors + f"@define-color card {solid};" + STYLE).encode())
    Gtk.StyleContext.add_provider_for_screen(
        Gdk.Screen.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_USER)

    win = None
    state = {"left": 8, "enter": 0, "leave": 0, "centre": 800, "player": None, "open": False, "art": None, "dragging": False}
    w = {}

    def build():
        win = Gtk.Window()
        GtkLayerShell.init_for_window(win)
        GtkLayerShell.set_namespace(win, "media-widget")
        GtkLayerShell.set_layer(win, GtkLayerShell.Layer.TOP)
        GtkLayerShell.set_anchor(win, GtkLayerShell.Edge.TOP, True)
        GtkLayerShell.set_anchor(win, GtkLayerShell.Edge.LEFT, True)
        GtkLayerShell.set_margin(win, GtkLayerShell.Edge.LEFT, state["left"])
        GtkLayerShell.set_margin(win, GtkLayerShell.Edge.TOP, MARGIN_TOP)
        win.set_app_paintable(True)

        card = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6)
        card.set_name("card")
        card.set_size_request(CARD_W - 2, -1)

        header = Gtk.Box()
        app = Gtk.Label(xalign=0)
        app.set_name("app")
        goto = Gtk.Button(label="󰁔")
        goto.set_name("goto")
        goto.set_relief(Gtk.ReliefStyle.NONE)
        goto.set_tooltip_text("Go to app")
        goto.connect("clicked", lambda *_: state["player"] and focus_app(state["player"]))
        header.pack_start(app, True, True, 0)
        header.pack_start(goto, False, False, 0)
        card.pack_start(header, False, False, 0)

        top = Gtk.Box(spacing=10)
        art = Gtk.Image()
        art.set_name("art")
        art.set_size_request(ART, ART)
        text = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
        text.set_valign(Gtk.Align.CENTER)
        title = Gtk.Label(xalign=0)
        title.set_name("title")
        title.set_ellipsize(3)
        title.set_max_width_chars(20)
        artist = Gtk.Label(xalign=0)
        artist.set_name("artist")
        artist.set_ellipsize(3)
        artist.set_max_width_chars(24)
        text.pack_start(title, False, False, 0)
        text.pack_start(artist, False, False, 0)
        top.pack_start(art, False, False, 0)
        top.pack_start(text, True, True, 0)
        card.pack_start(top, False, False, 0)

        seek = Gtk.Scale.new_with_range(Gtk.Orientation.HORIZONTAL, 0, 1, 1)
        seek.set_draw_value(False)

        def on_press(*_):
            state["dragging"] = True

        def on_release(*_):
            state["dragging"] = False
            if state["player"]:
                playerctl("-p", state["player"], "position", str(seek.get_value()))

        seek.connect("button-press-event", on_press)
        seek.connect("button-release-event", on_release)
        times = Gtk.Box()
        pos = Gtk.Label(xalign=0)
        pos.set_name("time")
        end = Gtk.Label(xalign=1)
        end.set_name("time")
        times.pack_start(pos, True, True, 0)
        times.pack_start(end, True, True, 0)
        bar = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=2)
        bar.pack_start(seek, False, False, 0)
        bar.pack_start(times, False, False, 0)
        card.pack_start(bar, False, False, 0)

        buttons = Gtk.Box(spacing=6)
        buttons.set_halign(Gtk.Align.CENTER)

        def button(label, cmd, name=None):
            b = Gtk.Button(label=label)
            if name:
                b.set_name(name)
            b.set_relief(Gtk.ReliefStyle.NONE)
            b.connect("clicked", lambda *_: state["player"] and playerctl("-p", state["player"], cmd))
            buttons.pack_start(b, False, False, 0)
            return b

        button("󰒮", "previous")
        w["play"] = button("󰏤", "play-pause", "play")
        button("󰒭", "next")
        card.pack_start(buttons, False, False, 0)

        w.update(app=app, art=art, title=title, artist=artist, seek=seek, pos=pos, end=end)
        win.add(card)
        state["art"] = None
        return win

    def tick():
        nonlocal win
        if not state["open"]:
            return True
        name, status = pick_player()
        if name is None:
            state["open"] = False
            state["player"] = None
            if win:
                win.destroy()
                win = None
            return True
        state["player"] = name
        if win is None:
            win = build()
            win.show_all()
        meta = playerctl("-p", name, "metadata", "--format",
                         "{{title}}\t{{artist}}\t{{mpris:length}}\t{{mpris:artUrl}}").split("\t")
        meta += [""] * (4 - len(meta))
        w["app"].set_text(app_name(name).upper())
        w["title"].set_text(meta[0] or name)
        w["artist"].set_text(meta[1])
        w["play"].set_label("󰏤" if status == "Playing" else "󰐊")
        length = int(meta[2]) / 1e6 if meta[2].isdigit() else 0
        try:
            pos = float(playerctl("-p", name, "position"))
        except ValueError:
            pos = 0
        seek = w["seek"]
        seek.set_sensitive(length > 0)
        if length:
            seek.set_range(0, length)
            if not state["dragging"]:
                seek.set_value(pos)
        w["pos"].set_text(clock(pos))
        w["end"].set_text(clock(length) if length else "")
        if meta[3] != state["art"]:
            state["art"] = meta[3]
            path = cover_path(meta[3])
            try:
                pix = GdkPixbuf.Pixbuf.new_from_file_at_scale(path, ART, ART, True) if path else None
            except GLib.Error:
                pix = None
            w["art"].set_from_pixbuf(pix) if pix else w["art"].clear()
        return True

    def pointer():
        """(x, y, monitor) of the pointer in logical px, or None."""
        try:
            pos = json.loads(playerctl_hypr("cursorpos"))
            if pos["y"] > BAR_H + 400:  # nowhere near the bar or the card
                return pos["x"], pos["y"], None
            mons = json.loads(playerctl_hypr("monitors"))
            mon = next(m for m in mons if m["focused"])
            return pos["x"] - mon["x"], pos["y"] - mon["y"], mon
        except (OSError, ValueError, KeyError, StopIteration, subprocess.SubprocessError):
            return None

    def hover():
        """Open the card while the pointer is over the bar's media modules or the card."""
        nonlocal win
        p = pointer()
        over_trigger = over_card = False
        if p and p[2]:
            x, y, mon = p
            centre = mon["width"] / (mon.get("scale") or 1) / 2
            # media modules sit just left of the (centred) clock
            over_trigger = y < BAR_H and centre - TRIGGER[0] < x < centre - TRIGGER[1]
            if win:
                left = state["left"]
                height = win.get_allocated_height() + MARGIN_TOP
                over_card = left < x < left + CARD_W and 0 <= y < BAR_H + height
            state["centre"] = centre
        if over_trigger and not state["open"]:
            state["enter"] += 1
            if state["enter"] >= 2:
                state["open"] = True
                state["left"] = int(max(8, state["centre"] - (TRIGGER[0] + TRIGGER[1]) / 2 - CARD_W / 2))
                tick()
        elif not over_trigger:
            state["enter"] = 0
        if state["open"]:
            state["leave"] = 0 if (over_trigger or over_card) else state["leave"] + 1
            if state["leave"] >= 3:
                state["open"] = False
                if win:
                    win.destroy()
                    win = None
        return True

    with open(PIDFILE, "w") as f:
        f.write(str(os.getpid()))
    GLib.timeout_add(500, tick)
    GLib.timeout_add(120, hover)
    Gtk.main()


if __name__ == "__main__":
    main()
