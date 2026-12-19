-- ================================================================
--  DEFAULT PROGRAMS
--  Used by keybindings.lua and autostart.lua
-- ================================================================

return {
    terminal    = "ghostty",
    fileManager = "nautilus",
    browser     = "ardia",
    menu        = "hyprlauncher",
    -- AppImage in ~/.local/bin (not on Hyprland's PATH, so full path)
    launcher    = os.getenv("HOME") .. "/.local/bin/vicinae",
    bar         = "waybar",
    -- auto-hides, shows when the pointer touches the bottom edge
    dock        = os.getenv("HOME") .. "/.config/hypr/scripts/dock-start.sh", -- nwg-dock-hyprland, retries at boot, log in ~/.cache/nwg-dock.log
}
