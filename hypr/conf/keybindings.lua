-- ================================================================
--  KEYBINDINGS
--  https://wiki.hypr.land/Configuring/Basics/Binds/
-- ================================================================

local programs = require("conf.programs")
local mainMod  = "SUPER"

-- ---------------------------------------------------------------
--  Apps
-- ---------------------------------------------------------------
hl.bind(mainMod .. " + T", hl.dsp.exec_cmd(programs.terminal))
hl.bind(mainMod .. " + SHIFT + T", hl.dsp.exec_cmd(programs.terminal .. " -e tuios"))
hl.bind(mainMod .. " + E", hl.dsp.exec_cmd(programs.fileManager))
hl.bind(mainMod .. " + B", hl.dsp.exec_cmd(programs.browser))
hl.bind(mainMod .. " + SHIFT + B", hl.dsp.exec_cmd("btrfs-assistant")) -- snapshots (Snapper GUI)
hl.bind(mainMod .. " + SHIFT + I", hl.dsp.exec_cmd("localsend"))
hl.bind(mainMod .. " + R", hl.dsp.exec_cmd(programs.menu))
hl.bind(mainMod .. " + SPACE", hl.dsp.exec_cmd(programs.launcher .. " toggle"))

-- ---------------------------------------------------------------
--  Keyboard layout (us / sk, see input.lua)
-- ---------------------------------------------------------------
hl.bind("CTRL + SPACE", hl.dsp.exec_cmd("hyprctl switchxkblayout all next"))
hl.bind(mainMod .. " + P", hl.dsp.exec_cmd("monique")) -- monitor settings

-- ---------------------------------------------------------------
--  Notifications (Hokum, same as clicking the Waybar bell)
-- ---------------------------------------------------------------
hl.bind(mainMod .. " + N",         hl.dsp.exec_cmd("hokum dnd toggle")) -- toggle Do not disturb
hl.bind(mainMod .. " + SHIFT + N", hl.dsp.exec_cmd("hokum dismiss --all")) -- dismiss all

-- ---------------------------------------------------------------
--  Windows
-- ---------------------------------------------------------------
hl.bind(mainMod .. " + Q",         hl.dsp.window.close())
-- Float as a smaller centered window / tile again (same as waybar's Window button)
hl.bind(mainMod .. " + W",         hl.dsp.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/window-toggle.sh"))
-- Fill the screen but keep waybar visible
hl.bind(mainMod .. " + F",         hl.dsp.window.fullscreen({ mode = "maximized",  action = "toggle" }))
-- Real fullscreen, covers waybar
hl.bind(mainMod .. " + SHIFT + F", hl.dsp.window.fullscreen({ mode = "fullscreen", action = "toggle" }))
hl.bind(mainMod .. " + J",         hl.dsp.layout("togglesplit")) -- dwindle only

-- Move focus
hl.bind(mainMod .. " + left",  hl.dsp.focus({ direction = "left" }))
hl.bind(mainMod .. " + right", hl.dsp.focus({ direction = "right" }))
hl.bind(mainMod .. " + up",    hl.dsp.focus({ direction = "up" }))
hl.bind(mainMod .. " + down",  hl.dsp.focus({ direction = "down" }))
-- SUPER + TAB / SHIFT + TAB: cycle focus through the windows on the workspace,
-- bringing the focused one on top (window-cycle.py)
local windowCycle = os.getenv("HOME") .. "/.config/hypr/scripts/window-cycle.py"
hl.bind(mainMod .. " + Tab",         hl.dsp.exec_cmd(windowCycle .. " next"))
hl.bind(mainMod .. " + SHIFT + Tab", hl.dsp.exec_cmd(windowCycle .. " prev"))

-- Resize active window (hold to keep resizing)
-- SUPER + = / -          wider / narrower
-- SUPER + SHIFT + = / -  taller / shorter
hl.bind(mainMod .. " + equal",         hl.dsp.window.resize({ x = 40,  y = 0,   relative = true }), { repeating = true })
hl.bind(mainMod .. " + minus",         hl.dsp.window.resize({ x = -40, y = 0,   relative = true }), { repeating = true })
hl.bind(mainMod .. " + SHIFT + equal", hl.dsp.window.resize({ x = 0,   y = 40,  relative = true }), { repeating = true })
hl.bind(mainMod .. " + SHIFT + minus", hl.dsp.window.resize({ x = 0,   y = -40, relative = true }), { repeating = true })

-- Move / resize with mouse (LMB / RMB drag)
hl.bind(mainMod .. " + mouse:272", hl.dsp.window.drag(),   { mouse = true })
hl.bind(mainMod .. " + mouse:273", hl.dsp.window.resize(), { mouse = true })

-- ---------------------------------------------------------------
--  Workspaces
-- ---------------------------------------------------------------
-- SUPER + [0-9]          switch workspace
-- SUPER + SHIFT + [0-9]  move window to workspace
for i = 1, 10 do
    local key = i % 10 -- workspace 10 is key 0
    hl.bind(mainMod .. " + " .. key,         hl.dsp.focus({ workspace = i }))
    hl.bind(mainMod .. " + SHIFT + " .. key, hl.dsp.window.move({ workspace = i }))
end

-- Scratchpad
hl.bind(mainMod .. " + S",         hl.dsp.workspace.toggle_special("magic"))
hl.bind(mainMod .. " + CTRL + S",  hl.dsp.window.move({ workspace = "special:magic" })) -- SUPER + SHIFT + S is screenshots

-- Scroll through workspaces
hl.bind(mainMod .. " + mouse_down", hl.dsp.focus({ workspace = "r+1" }))
hl.bind(mainMod .. " + mouse_up",   hl.dsp.focus({ workspace = "r-1" }))

-- ---------------------------------------------------------------
--  Session
-- ---------------------------------------------------------------
hl.bind(mainMod .. " + L", hl.dsp.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/lock.sh")) -- lock screen (focused display only)
-- Agent mode: off -> on -> intelligent -> off. Awake, lid close locks instead (agent-mode.sh, robot icon in waybar)
hl.bind(mainMod .. " + SHIFT + U", hl.dsp.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/agent-mode.sh toggle"))
hl.bind(mainMod .. " + M", hl.dsp.exec_cmd("command -v hyprshutdown >/dev/null 2>&1 && hyprshutdown || hyprctl dispatch 'hl.dsp.exit()'"))

-- Power button: opens the power menu (power-menu.py)
-- The firmware sends one instant press however long the button is held,
-- and drops quick second presses, so long / double press can't be used.
-- logind leaves the button to us while the inhibitor from autostart.lua
-- runs (without Hyprland, logind's suspend applies). On the lock screen
-- the menu can't show, so the button sleeps there.
local powerMenu = os.getenv("HOME") .. "/.config/hypr/scripts/power-menu.py"
hl.bind("XF86PowerOff", hl.dsp.exec_cmd("pidof hyprlock >/dev/null && systemctl suspend || " .. powerMenu), { locked = true })

-- ---------------------------------------------------------------
--  Screenshots
-- ---------------------------------------------------------------
-- Print: whole screen to file + clipboard
-- SUPER + SHIFT + S: snipping menu (area / window / screen, recording); press again to stop recording
hl.bind("Print",                   hl.dsp.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/screenshot.sh full"))
hl.bind(mainMod .. " + SHIFT + S", hl.dsp.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/screenshot.sh menu"))

-- ---------------------------------------------------------------
--  Theme
-- ---------------------------------------------------------------
-- Toggle dark (Flat Remix Blue Darkest) / light (Flat Remix Blue Light)
hl.bind(mainMod .. " + SHIFT + M", hl.dsp.exec_cmd(os.getenv("HOME") .. "/.config/hypr/scripts/theme-toggle.sh"))

-- ---------------------------------------------------------------
--  Media / hardware keys
-- ---------------------------------------------------------------
hl.bind("XF86AudioRaiseVolume",  hl.dsp.exec_cmd("wpctl set-volume -l 1 @DEFAULT_AUDIO_SINK@ 5%+"), { locked = true, repeating = true })
hl.bind("XF86AudioLowerVolume",  hl.dsp.exec_cmd("wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-"),      { locked = true, repeating = true })
hl.bind("XF86AudioMute",         hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SINK@ toggle"),     { locked = true, repeating = true })
hl.bind("XF86AudioMicMute",      hl.dsp.exec_cmd("wpctl set-mute @DEFAULT_AUDIO_SOURCE@ toggle"),   { locked = true, repeating = true })
hl.bind("XF86MonBrightnessUp",   hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%+"),                    { locked = true, repeating = true })
hl.bind("XF86MonBrightnessDown", hl.dsp.exec_cmd("brightnessctl -e4 -n2 set 5%-"),                    { locked = true, repeating = true })

-- Requires playerctl
hl.bind("XF86AudioNext",  hl.dsp.exec_cmd("playerctl next"),       { locked = true })
hl.bind("XF86AudioPause", hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPlay",  hl.dsp.exec_cmd("playerctl play-pause"), { locked = true })
hl.bind("XF86AudioPrev",  hl.dsp.exec_cmd("playerctl previous"),   { locked = true })

-- ---------------------------------------------------------------
--  Double-tap SUPER: dock mode (dock + number badges)
--    1..9    focus or launch the Nth pinned dock app
--    Esc / SUPER / any other key   leave
--  A single SUPER does nothing, so SUPER shortcuts in apps stay untouched.
--  Daemon signals: dock-empty.py USR2 hold / USR1 let go,
--  dock-numbers.py USR1 show / USR2 hide, dock SIGRTMIN+2 (36) show.
-- ---------------------------------------------------------------
local DOUBLE_TAP_MS = 350

local dockOpen  = hl.dsp.exec_cmd("kill -USR2 $(cat $XDG_RUNTIME_DIR/dock-empty.pid); pkill -36 -x nwg-dock-hyprla; kill -USR1 $(cat $XDG_RUNTIME_DIR/dock-numbers.pid)")
local dockClose = hl.dsp.exec_cmd("kill -USR2 $(cat $XDG_RUNTIME_DIR/dock-numbers.pid); kill -USR1 $(cat $XDG_RUNTIME_DIR/dock-empty.pid)")

-- milliseconds since boot (10 ms steps), without forking
local function now_ms()
    local f = io.open("/proc/uptime")
    if not f then return 0 end
    local up = f:read("n")
    f:close()
    return math.floor(up * 1000)
end

local function leaveDockMode()
    hl.dispatch(hl.dsp.submap("reset"))
    hl.dispatch(dockClose)
end

-- Hyprland skips the release when another key was pressed while SUPER was
-- down, so SUPER + F etc. never count as a tap. The release can arrive as
-- "Super_L" or "SUPER + Super_L", so both are bound; one release seen twice
-- (< 40 ms apart) counts once.
local lastTap = -1000
local function superTap()
    local t = now_ms()
    local gap = t - lastTap
    if gap < 40 then return end
    if gap <= DOUBLE_TAP_MS then
        lastTap = -1000
        hl.dispatch(dockOpen)
        hl.dispatch(hl.dsp.submap("dock"))
        -- same 10 s failsafe as the daemons, so a forgotten dock mode
        -- does not swallow the next key
        hl.timer(function()
            if hl.get_current_submap() == "dock" then leaveDockMode() end
        end, { timeout = 10000, type = "oneshot" })
    else
        lastTap = t
    end
end
hl.bind("Super_L",       superTap, { release = true })
hl.bind("SUPER + Super_L", superTap, { release = true })

hl.define_submap("dock", function()
    local dockApp = os.getenv("HOME") .. "/.config/hypr/scripts/dock-app.py "
    for i = 1, 9 do
        hl.bind(tostring(i), function()
            leaveDockMode()
            hl.dispatch(hl.dsp.exec_cmd(dockApp .. i))
        end)
    end
    hl.bind("Super_L",       leaveDockMode, { release = true })
    hl.bind("SUPER + Super_L", leaveDockMode, { release = true })
    hl.bind("catchall",    leaveDockMode)
end)
