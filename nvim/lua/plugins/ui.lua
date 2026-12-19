return {
  -- no file explorer inside nvim: files are browsed in the tuios rail
  {
    "folke/snacks.nvim",
    opts = { explorer = { enabled = false } },
    keys = {
      { "<leader>e", false },
      { "<leader>E", false },
      { "<leader>fe", false },
      { "<leader>fE", false },
    },
  },

  -- the top bar lists nvim tabs, since files from tuios open as tabs
  {
    "akinsho/bufferline.nvim",
    opts = { options = { mode = "tabs", always_show_bufferline = false } },
  },
}
