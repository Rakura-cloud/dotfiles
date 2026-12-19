#!/usr/bin/env python3
# ================================================================
#  Power menu (power button, see keybindings.lua)
#
#  Dims the focused monitor and shows a toolbar in the style of the
#  snipping overlay (snip.py), in the middle of the screen:
#    [sleep | lock | restart | shut down]   (shut down in red)
#
#    arrows / Tab   move between buttons
#    Enter / Space  pick
#    Esc, click outside the bar   cancel
# ================================================================

import json
import os
import signal
import subprocess
import sys

# gtk4-layer-shell must be loaded before libwayland-client
LAYER_SHELL = "/usr/lib/libgtk4-layer-shell.so"
if LAYER_SHELL not in os.environ.get("LD_PRELOAD", ""):
    os.environ["LD_PRELOAD"] = LAYER_SHELL
    os.execv(sys.executable, [sys.executable, *sys.argv])

import gi

gi.require_version("GLibUnix", "2.0")
gi.require_version("Gdk", "4.0")
gi.require_version("Gtk", "4.0")
gi.require_version("Gtk4LayerShell", "1.0")
from gi.repository import Gdk, GLib, GLibUnix, Gtk, Gtk4LayerShell as LayerShell

# (label, icon, command, css class); the first one has focus, so Enter sleeps
ACTIONS = [
    ("Sleep",     "system-suspend-symbolic",     "systemctl suspend",     None),
    ("Lock",      "system-lock-screen-symbolic", "loginctl lock-session", None),
    ("Restart",   "system-reboot-symbolic",      "systemctl reboot",      None),
    ("Shut down", "system-shutdown-symbolic",    "systemctl poweroff",    "danger"),
]

# same look as snip.py's toolbar
CSS = b"""
window.power-menu {
    background: alpha(black, 0.45);
}
.power-bar {
    background: alpha(#1e1e1e, 0.95);
    color: white;
    border-radius: 12px;
    padding: 6px;
    box-shadow: 0 4px 16px alpha(black, 0.5);
}
.power-bar button {
    min-width: 76px;
    min-height: 64px;
    padding: 0;
    border-radius: 8px;
    background: none;
    color: white;
    box-shadow: none;
    border: none;
    outline: none;
}
.power-bar button:hover         { background: alpha(white, 0.12); }
.power-bar button:focus-visible { background: alpha(white, 0.24); }
.power-bar button.danger               { color: #ff5f57; }
.power-bar button.danger:hover         { background: alpha(#ff5f57, 0.16); }
.power-bar button.danger:focus-visible { background: alpha(#ff5f57, 0.28); }
.power-bar button label {
    font-size: 0.85em;
}
"""


def focused_monitor():
    mons = json.loads(subprocess.check_output(["hyprctl", "-j", "monitors"]))
    return next(m["name"] for m in mons if m["focused"])


class PowerMenu(Gtk.Application):
    def __init__(self):
        super().__init__(application_id="local.power-menu")
        self.command = None
        self.win = None

    def do_activate(self):
        # launched again while open (power button pressed again)
        if self.win:
            self.win.present()
            return

        # above USER: ~/.config/gtk-4.0/gtk.css imports the whole theme,
        # whose opaque window background would hide the dimmed screen
        provider = Gtk.CssProvider()
        provider.load_from_data(CSS)
        Gtk.StyleContext.add_provider_for_display(
            Gdk.Display.get_default(), provider, Gtk.STYLE_PROVIDER_PRIORITY_USER + 1)

        win = Gtk.ApplicationWindow(application=self)
        self.win = win
        win.add_css_class("power-menu")
        LayerShell.init_for_window(win)
        LayerShell.set_layer(win, LayerShell.Layer.OVERLAY)
        LayerShell.set_namespace(win, "power-menu")
        LayerShell.set_keyboard_mode(win, LayerShell.KeyboardMode.EXCLUSIVE)
        LayerShell.set_exclusive_zone(win, -1)
        for edge in (LayerShell.Edge.TOP, LayerShell.Edge.BOTTOM,
                     LayerShell.Edge.LEFT, LayerShell.Edge.RIGHT):
            LayerShell.set_anchor(win, edge, True)
        name = focused_monitor()
        for m in Gdk.Display.get_default().get_monitors():
            if m.get_connector() == name:
                LayerShell.set_monitor(win, m)

        self.bar = self.toolbar()
        win.set_child(self.bar)

        keys = Gtk.EventControllerKey()
        keys.connect("key-pressed", self.on_key)
        win.add_controller(keys)

        click = Gtk.GestureClick()
        click.connect("released", self.on_click)
        win.add_controller(click)

        win.present()
        self.first.grab_focus()

        for sig in (signal.SIGINT, signal.SIGTERM):
            GLibUnix.signal_add(GLib.PRIORITY_DEFAULT, sig, self.quit)

    def toolbar(self):
        bar = Gtk.Box(halign=Gtk.Align.CENTER, valign=Gtk.Align.CENTER, spacing=2)
        bar.add_css_class("power-bar")

        self.first = None
        for label, icon, command, css in ACTIONS:
            content = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=6,
                              valign=Gtk.Align.CENTER)
            content.append(Gtk.Image(icon_name=icon, pixel_size=22))
            content.append(Gtk.Label(label=label))
            b = Gtk.Button(child=content)
            if css:
                b.add_css_class(css)
            b.connect("clicked", lambda _b, c=command: self.pick(c))
            bar.append(b)
            self.first = self.first or b
        return bar

    def on_key(self, ctl, keyval, keycode, state):
        if keyval == Gdk.KEY_Escape:
            self.quit()
            return True
        return False

    # a click on the dimmed background cancels
    def on_click(self, gesture, n, x, y):
        w = self.win.pick(x, y, Gtk.PickFlags.DEFAULT)
        if w is not self.bar and not (w and w.is_ancestor(self.bar)):
            self.quit()

    def pick(self, command):
        self.command = command
        self.quit()


def main():
    app = PowerMenu()
    app.run([])
    # run after the overlay is gone, so it never shows up on the lock screen
    if app.command:
        subprocess.Popen(app.command, shell=True, start_new_session=True)


if __name__ == "__main__":
    main()
