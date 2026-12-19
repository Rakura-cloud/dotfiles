-- ================================================================
--  MISC
-- ================================================================

hl.config({
    misc = {
        force_default_wallpaper = -1,    -- 0 or 1 disables the anime mascot wallpapers
        disable_hyprland_logo   = false,
    },
})

-- XWayland apps (ONLYOFFICE) render at native resolution instead of being
-- upscaled blurry by the 1.2 monitor scale; they scale themselves instead
hl.config({
    xwayland = {
        force_zero_scaling = true,
    },
})

-- ---------------------------------------------------------------
--  Minimize (from the window title in waybar)
--  Minimized windows live on the hidden special:minimized workspace.
--  Focusing one (dock click, ALT + number) brings it back to the
--  workspace you are on.
-- ---------------------------------------------------------------
local function minimized(w)
    return w and w.workspace and w.workspace.name == "special:minimized"
end

-- Showing the workspace first focuses whichever minimized window was
-- focused last, then the one asked for, so wait a moment and only bring
-- back the window that ends up focused.
local restorePending = false
local function restore()
    restorePending = false
    local w = hl.get_active_window()
    if not minimized(w) then return end
    local mon = w.monitor
    local ws = mon and mon.active_workspace
    if not ws then return end
    local win = "address:" .. w.address
    local special = mon.active_special_workspace
    if special and special.name == "special:minimized" then
        hl.dispatch(hl.dsp.workspace.toggle_special("minimized"))
    end
    hl.dispatch(hl.dsp.window.move({ workspace = ws.id, window = win }))
    hl.dispatch(hl.dsp.focus({ window = win }))
end

hl.on("window.active", function(w)
    if restorePending or not minimized(w) then return end
    restorePending = true
    hl.timer(restore, { timeout = 50, type = "oneshot" })
end)
