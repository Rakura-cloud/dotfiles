-- ================================================================
--  AUTOSTART
--  https://wiki.hypr.land/Configuring/Basics/Autostart/
-- ================================================================

local programs = require("conf.programs")

hl.on("hyprland.start", function()
    hl.exec_cmd("/usr/lib/hyprpolkitagent/hyprpolkitagent") -- password prompts for polkit apps (Btrfs Assistant, ...)
    hl.exec_cmd("hyprpaper") -- wallpaper, see hyprpaper.conf
    hl.exec_cmd(programs.bar)
    hl.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/workspaces.py watch") -- workspace numbers in waybar
    hl.exec_cmd(programs.dock) -- pinned apps live in ~/.cache/nwg-dock-pinned
    hl.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/dock-empty.py") -- dock stays visible when no window overlaps it
    hl.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/dock-numbers.py run") -- SUPER badges over dock icons
    hl.exec_cmd("systemctl --user start hokum.service") -- notifications (Hokum)
    hl.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/media-widget.py") -- media controls card, opened from the waybar media module
    hl.exec_cmd("hypridle") -- locks with hyprlock before sleep (lid close), see hypridle.conf
    -- power button opens the power menu, see keybindings.lua
    hl.exec_cmd("systemd-inhibit --what=handle-power-key --who=Hyprland --why='Power button opens the power menu' --mode=block sleep infinity")
    hl.exec_cmd(programs.launcher .. " server") -- launcher backend, needed for SUPER + SPACE
end)
