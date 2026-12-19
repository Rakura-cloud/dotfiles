-- Options are automatically loaded before lazy.nvim startup
-- Default options that are always set: https://github.com/LazyVim/LazyVim/blob/main/lua/lazyvim/config/options.lua
-- Add any additional options here

-- no netrw either: the tuios rail is the file explorer
vim.g.loaded_netrw = 1
vim.g.loaded_netrwPlugin = 1

-- Use the colorscheme for syntax only: drop the backgrounds it paints on the
-- editor chrome so the terminal shows through.
local bare = {
  "Normal", "NormalNC", "NormalFloat", "FloatBorder", "FloatTitle",
  "SignColumn", "FoldColumn", "LineNr", "CursorLineNr", "EndOfBuffer",
  "StatusLine", "StatusLineNC", "TabLine", "TabLineFill", "TabLineSel",
  "WinBar", "WinBarNC", "WinSeparator", "VertSplit", "MsgArea",
}
vim.api.nvim_create_autocmd("ColorScheme", {
  group = vim.api.nvim_create_augroup("syntax_only_theme", { clear = true }),
  callback = function()
    for _, name in ipairs(bare) do
      local hl = vim.api.nvim_get_hl(0, { name = name, link = false })
      hl.bg, hl.ctermbg = nil, nil
      vim.api.nvim_set_hl(0, name, hl)
    end
  end,
})

-- tuios: listen on a socket named after this pane, so the rail's `o` can open
-- files here as new tabs (see ~/.local/bin/tuios-nvim-open)
if vim.env.TUIOS_PANE_ID then
  local dir = (vim.env.XDG_RUNTIME_DIR or "/tmp") .. "/nvim-tuios"
  vim.fn.mkdir(dir, "p")
  local sock = dir .. "/" .. vim.env.TUIOS_PANE_ID .. ".sock"
  os.remove(sock)
  if pcall(vim.fn.serverstart, sock) then
    local group = vim.api.nvim_create_augroup("tuios_server", { clear = true })
    -- the newest touch marks the nvim used last
    vim.api.nvim_create_autocmd({ "VimEnter", "FocusGained" }, {
      group = group,
      callback = function()
        local now = os.time()
        vim.uv.fs_utime(sock, now, now)
      end,
    })
    vim.api.nvim_create_autocmd("VimLeavePre", {
      group = group,
      callback = function()
        os.remove(sock)
      end,
    })
  end
end
