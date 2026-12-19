-- ================================================================
--  INPUT - keyboard, mouse, touchpad, gestures
--  https://wiki.hypr.land/Configuring/Basics/Variables/#input
-- ================================================================

hl.config({
    input = {
        kb_layout  = "us,sk", -- CTRL + SPACE switches, see keybindings.lua
        kb_variant = "",
        kb_model   = "",
        kb_options = "",
        kb_rules   = "",

        follow_mouse = 1,

        sensitivity = 0, -- -1.0 - 1.0, 0 means no modification

        touchpad = {
            natural_scroll = true,
        },
    },

    gestures = {
        -- swipe to the next/previous workspace number, empty ones included
        workspace_swipe_use_r = true,
    },
})

-- 3-finger horizontal swipe switches workspaces
hl.gesture({
    fingers   = 3,
    direction = "horizontal",
    action    = "workspace",
})

-- Per-device settings, see https://wiki.hypr.land/Configuring/Advanced-and-Cool/Devices/
-- hl.device({
--     name        = "epic-mouse-v1",
--     sensitivity = -0.5,
-- })
