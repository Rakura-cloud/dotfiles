-- ================================================================
--  MONITORS
--  https://wiki.hypr.land/Configuring/Basics/Monitors/
-- ================================================================

-- Laptop screen: native 1920x1080, scaled 1.2 (= 1600x900 workspace)
hl.monitor({
    output   = "eDP-1",
    mode     = "1920x1080@59.93",
    position = "0x0",
    scale    = 1.2,
})

-- Any other monitor: preferred resolution, automatic position and scale
hl.monitor({
    output   = "",
    mode     = "preferred",
    position = "auto",
    scale    = "auto",
})
