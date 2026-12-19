#!/usr/bin/env bash
# ================================================================
#  Toggle GTK theme between dark and light  (SUPER + SHIFT + M)
#
#  Dark:  Flat-Remix-GTK-Blue-Darkest
#  Light: Flat-Remix-GTK-Blue-Light
#
#  Usage: theme-toggle.sh            toggle
#         theme-toggle.sh dark|light set explicitly
# ================================================================

DARK_THEME="Flat-Remix-GTK-Blue-Darkest"
LIGHT_THEME="Flat-Remix-GTK-Blue-Light"
DARK_ICONS="Papirus-Dark"
LIGHT_ICONS="Papirus-Light"
THEMES_DIR="$HOME/.local/share/themes"
GTK4_DIR="$HOME/.config/gtk-4.0"
WAYBAR_DIR="$HOME/.config/waybar"
WALLPAPER_DIR="$HOME/Pictures/Wallpapers"

current="$(gsettings get org.gnome.desktop.interface color-scheme)"

case "$1" in
    dark|light) mode="$1" ;;
    *)          [ "$current" = "'prefer-dark'" ] && mode="light" || mode="dark" ;;
esac

if [ "$mode" = "dark" ]; then
    theme="$DARK_THEME"
    icons="$DARK_ICONS"
    scheme="prefer-dark"
else
    theme="$LIGHT_THEME"
    icons="$LIGHT_ICONS"
    scheme="prefer-light"
fi

# GTK3 apps + dark/light preference for everything that follows it
gsettings set org.gnome.desktop.interface gtk-theme    "$theme"
gsettings set org.gnome.desktop.interface color-scheme "$scheme"

# Icons: Papirus-Dark has light symbolic icons, Papirus-Light dark ones
# (Vicinae picks its own per theme, see ~/.config/vicinae/settings.json)
gsettings set org.gnome.desktop.interface icon-theme "$icons"
sed -i "s/^gtk-icon-theme-name=.*/gtk-icon-theme-name=$icons/" \
    "$HOME/.config/gtk-3.0/settings.ini" "$GTK4_DIR/settings.ini"
sed -i "s/^icon_theme=.*/icon_theme=$icons/" "$HOME/.config/qt6ct/qt6ct.conf"

# GTK4 / libadwaita apps (Nautilus, ...) read ~/.config/gtk-4.0
# gtk.css holds our overrides and @imports theme.css, so only relink theme.css
mkdir -p "$GTK4_DIR"
ln -sfn "$THEMES_DIR/$theme/libadwaita/gtk.css" "$GTK4_DIR/theme.css"
ln -sfn "$THEMES_DIR/$theme/libadwaita/assets"  "$GTK4_DIR/assets"

# GTK4 only reads gtk.css at startup, and Nautilus stays alive in the
# background, so restart it, reopening each window in the same folder on
# the same workspace (without switching to it)
if pgrep -x nautilus >/dev/null; then
    # "<workspace>\t<uri>" per window: hyprctl knows workspaces + titles,
    # Nautilus' D-Bus knows locations; match them by folder name (= title)
    windows=$(python3 - <<'PY'
import json, os, subprocess, urllib.parse
locs = subprocess.check_output([
    "gdbus", "call", "--session", "--dest", "org.freedesktop.FileManager1",
    "--object-path", "/org/freedesktop/FileManager1", "--method",
    "org.freedesktop.DBus.Properties.Get", "org.freedesktop.FileManager1",
    "OpenWindowsWithLocations"], text=True)
uris = [u for u in locs.split("'") if "://" in u]
home = os.path.expanduser("~")
def name(uri):
    path = urllib.parse.unquote(urllib.parse.urlparse(uri).path).rstrip("/")
    return "Home" if path == home else os.path.basename(path)
clients = json.loads(subprocess.check_output(["hyprctl", "-j", "clients"]))
for c in clients:
    if c["class"] != "org.gnome.Nautilus":
        continue
    uri = next((u for u in uris if name(u) == c["title"]), uris[0] if uris else "file://" + home)
    if uri in uris:
        uris.remove(uri)
    print(f'{c["workspace"]["name"]}\t{uri}')
PY
)
    nautilus -q
    # wait for the old instance to exit, or new windows would go to it
    for _ in $(seq 50); do pgrep -x nautilus >/dev/null || break; sleep 0.1; done
    nautilus_windows() {
        hyprctl clients -j | python3 -c 'import json, sys
for c in json.load(sys.stdin):
    if c["class"] == "org.gnome.Nautilus": print(c["address"])'
    }
    # Nautilus is single-instance, so exec rules don't stick to its windows:
    # open each folder, wait for the new window, then move it (no follow)
    while IFS=$'\t' read -r ws uri; do
        [ -n "$ws" ] || continue
        before=$(nautilus_windows)
        setsid -f nautilus --new-window "$uri" >/dev/null 2>&1
        for _ in $(seq 100); do # first window starts Nautilus, can take a few seconds
            new=$(comm -13 <(sort <<< "$before") <(nautilus_windows | sort) | head -1)
            [ -n "$new" ] && break
            sleep 0.1
        done
        [ -n "$new" ] && hyprctl dispatch "hl.dsp.window.move({ workspace = \"$ws\", window = \"address:$new\", follow = false })" >/dev/null
    done <<< "$windows"
fi

# Waybar: point colors.css at the right palette and reload the style
ln -sfn "colors-$mode.css" "$WAYBAR_DIR/colors.css"
pkill -SIGUSR2 -x waybar

# Hokum follows color-scheme (appearance "system"), nothing to do

# Dock: same idea, but it only reads CSS at startup, so restart it
# (with the same flags as autostart)
ln -sfn "colors-$mode.css" "$HOME/.config/nwg-dock-hyprland/colors.css"
if pgrep -x nwg-dock-hyprla >/dev/null; then
    dock_cmd=$(tr '\0' ' ' < /proc/"$(pgrep -x nwg-dock-hyprla | head -1)"/cmdline)
    pkill -x nwg-dock-hyprla
    for _ in $(seq 20); do pgrep -x nwg-dock-hyprla >/dev/null || break; sleep 0.1; done
    setsid -f $dock_cmd >/dev/null 2>&1
fi

# nmrs (Wi-Fi): has its own palette, same colors.css idea; it reads CSS only
# at startup and can linger without a window, so restart it, reopening the
# window only if one was open
ln -sfn "colors-$mode.css" "$HOME/.config/nmrs/colors.css"
if pgrep -x nmrs >/dev/null; then
    nmrs_open=$(hyprctl clients -j | grep -c '"class": "org.nmrs.ui"')
    pkill -x nmrs
    for _ in $(seq 20); do pgrep -x nmrs >/dev/null || break; sleep 0.1; done
    [ "$nmrs_open" -gt 0 ] && setsid -f nmrs >/dev/null 2>&1
fi

# pwvucontrol (audio), monique (monitors): libadwaita follows color-scheme
# live, but the Flat Remix CSS is only read at startup, so reopen them if open
for app in pwvucontrol monique; do
    pgrep -x "$app" >/dev/null || continue
    pkill -x "$app"
    for _ in $(seq 20); do pgrep -x "$app" >/dev/null || break; sleep 0.1; done
    setsid -f "$app" >/dev/null 2>&1
done

# Wallpaper: day image for light, night image for dark
[ "$mode" = "light" ] && wall="gnome-blobs-nord-day.jpg" || wall="gnome-blobs-nord-night.jpg"
ln -sfn "$wall" "$WALLPAPER_DIR/current.jpg"
hyprctl hyprpaper wallpaper ",$WALLPAPER_DIR/$wall,cover" >/dev/null 2>&1

# Hyprlock: colours read from colors.conf each time it locks
ln -sfn "colors-$mode.conf" "$HOME/.config/hypr/hyprlock/colors.conf"

# Ghostty follows color-scheme by itself (theme = light:...,dark:...)
