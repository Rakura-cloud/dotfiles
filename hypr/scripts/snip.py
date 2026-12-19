#!/usr/bin/env python3
# ================================================================
#  Snipping overlay (used by screenshot.sh menu)
#
#  Freezes the focused monitor, dims it and shows a toolbar like the
#  Windows snipping tool, at the bottom of the screen:
#    [photo | video]  [area | window | screen]  [x] Edit  [x]
#
#    area    drag a rectangle
#    window  click the highlighted window
#    screen  click anywhere
#    Edit    open screenshots in the annotation tool (remembered)
#    Esc     cancel
#
#  Prints the result on stdout for screenshot.sh:
#    shot <png>          cropped screenshot (from the frozen frame), to annotate
#    save <png>          same, but save it directly
#    record <x,y wxh>    region to record, in global logical coordinates
# ================================================================

import json
import os
import signal
import subprocess
import sys
import tempfile

# gtk4-layer-shell must be loaded before libwayland-client
LAYER_SHELL = "/usr/lib/libgtk4-layer-shell.so"
if LAYER_SHELL not in os.environ.get("LD_PRELOAD", ""):
    os.environ["LD_PRELOAD"] = LAYER_SHELL
    os.execv(sys.executable, [sys.executable, *sys.argv])

import cairo
import gi

gi.require_version("GLibUnix", "2.0")
gi.require_version("Gdk", "4.0")
gi.require_version("Gtk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")
from gi.repository import Gdk, GLib, GLibUnix, Gtk, Gtk4LayerShell as LayerShell

# remembered toolbar choices
STATE_FILE = os.path.join(
    os.environ.get("XDG_STATE_HOME", os.path.expanduser("~/.local/state")), "snip.json")

CSS = b"""
.snip-bar {
    background: alpha(#1e1e1e, 0.95);
    color: white;
    border-radius: 12px;
    padding: 6px;
    margin-bottom: 24px;
    box-shadow: 0 4px 16px alpha(black, 0.5);
}
.snip-toggle {
    padding: 0 8px;
}
.snip-toggle label {
    color: white;
}
.snip-toggle:disabled label {
    color: alpha(white, 0.4);
}
.snip-bar switch {
    min-width: 26px;
    min-height: 14px;
    padding: 2px;
    border: none;
    border-radius: 999px;
    background: alpha(white, 0.25);
    box-shadow: none;
    outline: none;
}
.snip-bar switch:checked {
    background: #2777ff;
}
.snip-bar switch:disabled {
    opacity: 0.4;
}
.snip-bar switch image {
    opacity: 0;
    -gtk-icon-size: 0;
    min-width: 0;
    min-height: 0;
    margin: 0;
    padding: 0;
}
.snip-bar switch slider {
    min-width: 12px;
    min-height: 12px;
    margin: 0;
    border: none;
    border-radius: 999px;
    background: white;
    box-shadow: 0 1px 2px alpha(black, 0.4);
}
.snip-bar button {
    min-width: 36px;
    min-height: 36px;
    padding: 0;
    border-radius: 8px;
    background: none;
    color: white;
    box-shadow: none;
    border: none;
    outline: none;
}
.snip-bar button:hover   { background: alpha(white, 0.12); }
.snip-bar button:checked { background: alpha(white, 0.24); }
.snip-bar separator {
    margin: 6px 6px;
    background: alpha(white, 0.25);
    min-width: 1px;
}
"""


def hyprctl(*args):
    return json.loads(subprocess.check_output(["hyprctl", "-j", *args]))


class Snip(Gtk.Application):
    def __init__(self):
        super().__init__(application_id="local.snip")
        self.result = None

        mon = next(m for m in hyprctl("monitors") if m["focused"])
        self.mon = mon
        # logical size/position; hyprctl reports physical pixels + scale
        self.lw = round(mon["width"] / mon["scale"])
        self.lh = round(mon["height"] / mon["scale"])
        self.mx, self.my = mon["x"], mon["y"]

        # frozen frame of the monitor, in physical pixels
        png = subprocess.check_output(["grim", "-o", mon["name"], "-"])
        self.frame_path = tempfile.mktemp(prefix="snip-frame-", suffix=".png")
        with open(self.frame_path, "wb") as f:
            f.write(png)
        self.frame = cairo.ImageSurface.create_from_png(self.frame_path)
        self.px = self.frame.get_width() / self.lw  # physical px per logical px

        self.windows = self.visible_windows()
        self.state = self.load_state()
        self.kind = "photo"
        self.mode = "area"
        self.sel = None    # (x, y, w, h) in monitor-local logical coords
        self.hover = None
        self.drag_start = None

    @staticmethod
    def load_state():
        state = {"annotate": True}
        try:
            with open(STATE_FILE) as f:
                state.update(json.load(f))
        except (OSError, ValueError):
            pass
        return state

    def save_state(self):
        os.makedirs(os.path.dirname(STATE_FILE), exist_ok=True)
        with open(STATE_FILE, "w") as f:
            json.dump(self.state, f)

    # windows on this monitor's active workspace, topmost first
    def visible_windows(self):
        ws = self.mon["activeWorkspace"]["id"]
        wins = [c for c in hyprctl("clients")
                if c["mapped"] and not c["hidden"] and c["workspace"]["id"] == ws]
        wins.sort(key=lambda c: (not c["floating"], c["focusHistoryID"]))
        return [(c["at"][0] - self.mx, c["at"][1] - self.my, *c["size"]) for c in wins]

    def do_activate(self):
        provider = Gtk.CssProvider()
        provider.load_from_data(CSS)
        Gtk.StyleContext.add_provider_for_display(
            Gdk.Display.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)

        win = Gtk.ApplicationWindow(application=self)
        self.win = win
        LayerShell.init_for_window(win)
        LayerShell.set_layer(win, LayerShell.Layer.OVERLAY)
        LayerShell.set_namespace(win, "snip")
        LayerShell.set_keyboard_mode(win, LayerShell.KeyboardMode.EXCLUSIVE)
        LayerShell.set_exclusive_zone(win, -1)
        for edge in (LayerShell.Edge.TOP, LayerShell.Edge.BOTTOM,
                     LayerShell.Edge.LEFT, LayerShell.Edge.RIGHT):
            LayerShell.set_anchor(win, edge, True)
        for m in Gdk.Display.get_default().get_monitors():
            if m.get_connector() == self.mon["name"]:
                LayerShell.set_monitor(win, m)

        self.canvas = Gtk.DrawingArea(hexpand=True, vexpand=True)
        self.canvas.set_draw_func(self.draw)
        self.canvas.set_cursor(Gdk.Cursor.new_from_name("crosshair"))

        drag = Gtk.GestureDrag()
        drag.connect("drag-begin", self.on_drag_begin)
        drag.connect("drag-update", self.on_drag_update)
        drag.connect("drag-end", self.on_drag_end)
        self.canvas.add_controller(drag)

        motion = Gtk.EventControllerMotion()
        motion.connect("motion", self.on_motion)
        self.canvas.add_controller(motion)

        keys = Gtk.EventControllerKey()
        keys.connect("key-pressed", self.on_key)
        win.add_controller(keys)

        overlay = Gtk.Overlay()
        overlay.set_child(self.canvas)
        overlay.add_overlay(self.toolbar())
        win.set_child(overlay)
        win.present()

        # quit cleanly (and remove the frozen frame) when killed
        for sig in (signal.SIGINT, signal.SIGTERM):
            GLibUnix.signal_add(GLib.PRIORITY_DEFAULT, sig, self.quit)

    def toolbar(self):
        bar = Gtk.Box(halign=Gtk.Align.CENTER, valign=Gtk.Align.END, spacing=2)
        bar.add_css_class("snip-bar")

        def group(items, setter, current):
            first = None
            for value, icon, tip in items:
                b = Gtk.ToggleButton(icon_name=icon, tooltip_text=tip)
                if first:
                    b.set_group(first)
                else:
                    first = b
                b.set_active(value == current)
                b.connect("toggled", lambda b, v=value: b.get_active() and setter(v))
                bar.append(b)

        group([("photo", "camera-photo-symbolic", "Screenshot"),
               ("video", "camera-video-symbolic", "Record")],
              self.set_kind, self.kind)
        bar.append(Gtk.Separator(orientation=Gtk.Orientation.VERTICAL))
        group([("area", "image-crop-symbolic", "Area"),
               ("window", "focus-windows-symbolic", "Window"),
               ("screen", "view-fullscreen-symbolic", "Full screen")],
              self.set_mode, self.mode)
        bar.append(Gtk.Separator(orientation=Gtk.Orientation.VERTICAL))

        # unchecked: screenshots go straight to the Screenshots folder
        self.annotate_toggle = Gtk.Box(
            spacing=8, valign=Gtk.Align.CENTER, sensitive=self.kind == "photo",
            tooltip_text="Open screenshots in the annotation tool")
        self.annotate_toggle.add_css_class("snip-toggle")
        self.annotate_toggle.append(Gtk.Label(label="Edit"))
        switch = Gtk.Switch(active=self.state["annotate"], valign=Gtk.Align.CENTER)
        switch.connect("notify::active", self.on_annotate_toggled)
        self.annotate_toggle.append(switch)
        bar.append(self.annotate_toggle)

        bar.append(Gtk.Separator(orientation=Gtk.Orientation.VERTICAL))
        close = Gtk.Button(icon_name="window-close-symbolic", tooltip_text="Cancel (Esc)")
        close.connect("clicked", lambda *_: self.quit())
        bar.append(close)
        return bar

    def on_annotate_toggled(self, switch, _pspec):
        self.state["annotate"] = switch.get_active()
        self.save_state()

    def set_kind(self, kind):
        self.kind = kind
        self.annotate_toggle.set_sensitive(kind == "photo")

    def set_mode(self, mode):
        self.mode = mode
        self.sel = self.hover = None
        self.canvas.queue_draw()

    # ------------------------------------------------------------ drawing
    def draw(self, area, cr, w, h):
        cr.save()
        cr.scale(1 / self.px, 1 / self.px)
        cr.set_source_surface(self.frame, 0, 0)
        cr.paint()
        cr.restore()

        # dim everything except the selection / hovered window / whole screen
        if self.mode == "screen":
            hole = (0, 0, w, h)
        else:
            hole = self.sel or (self.hover if self.mode == "window" else None)

        cr.set_source_rgba(0, 0, 0, 0.45)
        cr.set_fill_rule(cairo.FILL_RULE_EVEN_ODD)
        cr.rectangle(0, 0, w, h)
        if hole:
            cr.rectangle(*hole)
        cr.fill()

        if hole and self.mode != "screen":
            cr.set_source_rgba(1, 1, 1, 0.9)
            cr.set_line_width(2)
            cr.rectangle(*hole)
            cr.stroke()

    # ------------------------------------------------------------ input
    def window_at(self, x, y):
        for wx, wy, ww, wh in self.windows:
            if wx <= x < wx + ww and wy <= y < wy + wh:
                return (wx, wy, ww, wh)
        return None

    def on_motion(self, ctl, x, y):
        if self.mode == "window":
            hover = self.window_at(x, y)
            if hover != self.hover:
                self.hover = hover
                self.canvas.queue_draw()

    def on_drag_begin(self, gesture, x, y):
        self.drag_start = (x, y)
        if self.mode == "area":
            self.sel = (x, y, 0, 0)

    def on_drag_update(self, gesture, dx, dy):
        if self.mode != "area":
            return
        x0, y0 = self.drag_start
        x1, y1 = x0 + dx, y0 + dy
        self.sel = (min(x0, x1), min(y0, y1), abs(dx), abs(dy))
        self.canvas.queue_draw()

    def on_drag_end(self, gesture, dx, dy):
        x0, y0 = self.drag_start
        if self.mode == "area":
            if self.sel and self.sel[2] > 4 and self.sel[3] > 4:
                self.finish(self.sel)
            else:
                self.sel = None
                self.canvas.queue_draw()
        elif self.mode == "window":
            target = self.window_at(x0, y0)
            if target:
                self.finish(target)
        else:
            self.finish((0, 0, self.lw, self.lh))

    def on_key(self, ctl, keyval, keycode, state):
        if keyval == Gdk.KEY_Escape:
            self.quit()
            return True
        return False

    # ------------------------------------------------------------ result
    def finish(self, rect):
        x, y, w, h = (round(v) for v in rect)
        # clamp to the monitor
        x, y = max(0, x), max(0, y)
        w, h = min(w, self.lw - x), min(h, self.lh - y)

        if self.kind == "photo":
            p = self.px
            out = cairo.ImageSurface(cairo.FORMAT_ARGB32, round(w * p), round(h * p))
            cr = cairo.Context(out)
            cr.set_source_surface(self.frame, -round(x * p), -round(y * p))
            cr.paint()
            path = tempfile.mktemp(prefix="snip-", suffix=".png")
            out.write_to_png(path)
            self.result = f"{'shot' if self.state['annotate'] else 'save'} {path}"
        else:
            self.result = f"record {x + self.mx},{y + self.my} {w}x{h}"
        self.quit()


def main():
    app = Snip()
    try:
        app.run([])
    finally:
        os.unlink(app.frame_path)
    if app.result:
        print(app.result)


if __name__ == "__main__":
    main()
