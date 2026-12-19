-- tuios integration: https://tuios.dev/docs/neovim
return {
  -- Alt+arrows move through nvim splits, then on to the neighbouring tuios pane
  -- (needs appearance.nvim_navigation = true in ~/.config/tuios/config.toml)
  {
    "Tim4c/tuios-nvim-navigator",
    config = function()
      require("tuios-nvim-navigator").setup()
    end,
  },

  -- base16 colorscheme built from the active tuios theme/look (`tuios look apply`)
  {
    "nkapila6/tuios-look-sync.nvim",
    lazy = false,
    priority = 1000,
    dependencies = { "nvim-mini/mini.base16" },
    opts = { fallback = "tokyonight" },
  },
  { "LazyVim/LazyVim", opts = { colorscheme = "tuios" } },
}
