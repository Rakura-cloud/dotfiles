# Shared helpers for the media bar module and popup (media-status.py,
# media-widget.py): playerctl access, player choice, cover cache.

import hashlib
import json
import os
import subprocess
import time
import urllib.request

CACHE = os.path.expanduser("~/.cache/media-widget")


def playerctl(*args):
    try:
        return subprocess.run(["playerctl", *args], capture_output=True, text=True,
                              timeout=2).stdout.strip()
    except (OSError, subprocess.TimeoutExpired):
        return ""


PAUSE_GRACE = 30  # seconds a paused player stays in the bar
STAMP = os.path.join(CACHE, "last-playing")


def pick_player():
    """(name, status) of the player to show: a playing one, else one paused
    less than PAUSE_GRACE seconds ago."""
    paused = None
    for name in playerctl("-l").splitlines():
        status = playerctl("-p", name, "status")
        if status == "Playing":
            try:
                os.makedirs(CACHE, exist_ok=True)
                with open(STAMP, "w") as f:
                    f.write(str(time.time()))
            except OSError:
                pass
            return name, status
        if status == "Paused" and paused is None:
            paused = (name, status)
    if paused:
        try:
            last = float(open(STAMP).read())
        except (OSError, ValueError):
            last = 0
        if time.time() - last < PAUSE_GRACE:
            return paused
    return None, None


def clock(seconds):
    seconds = int(seconds)
    h, rest = divmod(seconds, 3600)
    m, s = divmod(rest, 60)
    return f"{h}:{m:02d}:{s:02d}" if h else f"{m}:{s:02d}"


def cover_path(url):
    """Local file for an mpris:artUrl (file:// or http(s)://, cached), or None."""
    if not url:
        return None
    if url.startswith("file://"):
        return url[7:]
    if not url.startswith("http"):
        return None
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, hashlib.sha1(url.encode()).hexdigest())
    if not os.path.exists(path):
        try:
            with urllib.request.urlopen(url, timeout=3) as r, open(path, "wb") as f:
                f.write(r.read())
        except (OSError, ValueError):
            return None
    return path


def mpris_prop(player, prop):
    """A string property of org.mpris.MediaPlayer2 ('' when unavailable)."""
    try:
        out = subprocess.run(
            ["busctl", "--user", "get-property", f"org.mpris.MediaPlayer2.{player}",
             "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2", prop],
            capture_output=True, text=True, timeout=2).stdout.strip()
    except (OSError, subprocess.SubprocessError):
        return ""
    return out[3:-1] if out.startswith('s "') and out.endswith('"') else ""


def app_name(player):
    """Display name of the app behind a player ('Mozilla zen' -> 'Zen')."""
    name = mpris_prop(player, "Identity") or player.split(".instance")[0].replace("_", " ")
    return name.removeprefix("Mozilla ").title()


def focus_app(player):
    """Focus the window of the app behind an mpris player; True if one was found."""
    # browsers all call themselves "firefox"; the desktop entry says which one
    names = {n.lower() for n in (mpris_prop(player, "DesktopEntry"),
                                 player.split(".instance")[0]) if n}
    try:
        clients = json.loads(subprocess.check_output(["hyprctl", "-j", "clients"], timeout=2))
    except (OSError, subprocess.SubprocessError, ValueError):
        return False
    for c in clients:
        cls = c["class"].lower()
        if c["mapped"] and cls and any(n in cls or cls in n for n in names):
            subprocess.run(["hyprctl", "dispatch",
                            f'hl.dsp.focus({{ window = "address:{c["address"]}" }})'],
                           capture_output=True)
            return True
    return False
