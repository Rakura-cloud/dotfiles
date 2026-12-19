-- ================================================================
--  WINDOW & WORKSPACE RULES
--  https://wiki.hypr.land/Configuring/Basics/Window-Rules/
--  https://wiki.hypr.land/Configuring/Basics/Workspace-Rules/
-- ================================================================

-- Ignore maximize requests from apps
hl.window_rule({
    name  = "suppress-maximize-events",
    match = { class = ".*" },

    suppress_event = "maximize",
})

-- Fix some dragging issues with XWayland
hl.window_rule({
    name  = "fix-xwayland-drags",
    match = {
        class      = "^$",
        title      = "^$",
        xwayland   = true,
        float      = true,
        fullscreen = false,
        pin        = false,
    },

    no_focus = true,
})

-- hyprland-run dialog
hl.window_rule({
    name  = "move-hyprland-run",
    match = { class = "hyprland-run" },

    move  = "20 monitor_h-120",
    float = true,
})

-- ---------------------------------------------------------------
--  Layer rules (bars, launchers, ...)
-- ---------------------------------------------------------------

-- Vicinae launcher: blurred background, no open/close animation
hl.layer_rule({
    name  = "vicinae-blur",
    match = { namespace = "vicinae" },

    blur         = true,
    ignore_alpha = 0,
})

hl.layer_rule({
    name  = "vicinae-no-animation",
    match = { namespace = "vicinae" },

    no_anim = true,
})

-- SUPER number badges over the dock: appear instantly
hl.layer_rule({
    name  = "dock-numbers-no-animation",
    match = { namespace = "dock-numbers" },

    no_anim = true,
})

-- ---------------------------------------------------------------
--  TUI apps opened from waybar (ghostty --class=local.tui.<app>):
--  floating, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-waybar-tui-apps",
    match = { class = "^local\\.tui\\..*$" },

    float  = true,
    size   = "1000 650",
    center = true,
})

-- ---------------------------------------------------------------
--  Satty (screenshot annotation, scripts/screenshot.sh):
--  floating, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-satty",
    match = { class = "^com\\.gabm\\.satty$" },

    float  = true,
    size   = "monitor_w*0.8 monitor_h*0.8",
    center = true,
})

-- ---------------------------------------------------------------
--  Overskride (Bluetooth, opened from waybar): floating, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-overskride",
    match = { class = "^io\\.github\\.kaii_lb\\.Overskride$" },

    float  = true,
    size   = "800 600",
    center = true,
})

-- ---------------------------------------------------------------
--  nmrs (Wi-Fi, opened from waybar): floating, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-nmrs",
    match = { class = "^org\\.nmrs\\.ui$" },

    float  = true,
    size   = "452 600",
    center = true,
})

-- ---------------------------------------------------------------
--  pwvucontrol (audio, opened from waybar): floating, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-pwvucontrol",
    match = { class = "^com\\.saivert\\.pwvucontrol$" },

    float  = true,
    size   = "800 600",
    center = true,
})

-- ---------------------------------------------------------------
--  LocalSend (SUPER + SHIFT + I): floating, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-localsend",
    match = { class = "^org\\.localsend\\.localsend_app$" },

    float  = true,
    size   = "400 620",
    center = true,
})

-- ---------------------------------------------------------------
--  Monique (monitor settings, SUPER + P): floating, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-monique",
    match = { class = "^com\\.github\\.monique$" },

    float  = true,
    size   = "1000 700",
    center = true,
})

-- ---------------------------------------------------------------
--  GNOME Calendar / Clocks / Weather (opened from waybar): floating,
--  centered windows instead of tiling
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-gnome-calendar",
    match = { class = "^org\\.gnome\\.Calendar$" },

    float  = true,
    size   = "1000 700",
    center = true,
})

hl.window_rule({
    name  = "float-gnome-clocks",
    match = { class = "^org\\.gnome\\.clocks$" },

    float  = true,
    size   = "720 600",
    center = true,
})

hl.window_rule({
    name  = "float-gnome-weather",
    match = { class = "^org\\.gnome\\.Weather$" },

    float  = true,
    size   = "800 620",
    center = true,
})

-- ---------------------------------------------------------------
--  Waydroid (full UI "Waydroid" and per-app "waydroid.<package>"
--  windows in multi-window mode): floating phone-sized, centered
-- ---------------------------------------------------------------
hl.window_rule({
    name  = "float-waydroid",
    match = { class = "^[Ww]aydroid.*$" },

    float  = true,
    size   = "400 820",
    center = true,
})
