-- ================================================================
--  APPEARANCE - gaps, borders, rounding, blur, shadows
--  https://wiki.hypr.land/Configuring/Basics/Variables/
-- ================================================================

hl.config({
    general = {
        -- gaps_in is applied to each window, so two neighbours are
        -- 2 * gaps_in apart: 2 + 2 = 4px between windows
        gaps_in  = 2,
        -- gap between windows and the screen edge
        gaps_out = 4,

        border_size = 1,

        col = {
            active_border   = "rgba(ffffffcc)", -- focused: white at 80%
            inactive_border = "rgba(ffffff1a)", -- others: white at 10%
        },

        -- Resize windows by dragging their borders / gaps
        resize_on_border = false,

        -- See https://wiki.hypr.land/Configuring/Advanced-and-Cool/Tearing/ first
        allow_tearing = false,

        layout = "dwindle",
    },

    decoration = {
        rounding       = 6,
        rounding_power = 2,

        active_opacity   = 1.0,
        inactive_opacity = 1.0,

        shadow = {
            enabled      = true,
            range        = 4,
            render_power = 3,
            color        = 0xee1a1a1a,
        },

        blur = {
            enabled  = true,
            size     = 3,
            passes   = 1,
            vibrancy = 0.1696,
        },
    },
})
