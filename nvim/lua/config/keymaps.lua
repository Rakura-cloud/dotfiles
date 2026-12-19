-- Keymaps are automatically loaded on the VeryLazy event
-- Default keymaps that are always set: https://github.com/LazyVim/LazyVim/blob/main/lua/lazyvim/config/keymaps.lua
-- Add any additional keymaps here

-- Pop the current file out of this nvim into a new tuios pane with its own nvim
vim.keymap.set("n", "<leader>wp", function()
  if not vim.env.TUIOS_ENV then
    return vim.notify("Not in a tuios pane", vim.log.levels.WARN)
  end
  local buf = vim.api.nvim_get_current_buf()
  local file = vim.api.nvim_buf_get_name(buf)
  if file == "" or vim.bo[buf].buftype ~= "" then
    return vim.notify("No file to pop out", vim.log.levels.WARN)
  end
  if vim.bo[buf].modified then
    return vim.notify("Save the file first", vim.log.levels.WARN)
  end
  local line = vim.fn.line(".")
  -- close it here first, so the new nvim gets no swap file warning
  if vim.fn.tabpagenr("$") > 1 then
    vim.cmd.tabclose()
  end
  Snacks.bufdelete({ buf = buf })
  vim.system({
    "tuios", "new-window", "-s", vim.env.TUIOS_SESSION, vim.fn.fnamemodify(file, ":t"),
    "--cwd", vim.fn.fnamemodify(file, ":h"), "--", "nvim", "+" .. line, file,
  }, {}, function(out)
    if out.code ~= 0 then
      vim.schedule(function()
        vim.notify("tuios new-window failed: " .. (out.stderr or ""), vim.log.levels.ERROR)
      end)
    end
  end)
end, { desc = "Pop file out to a new tuios pane" })
