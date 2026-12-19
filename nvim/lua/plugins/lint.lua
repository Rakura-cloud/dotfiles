return {
  -- golangci-lint for Go, on top of gopls' own checks
  {
    "mfussenegger/nvim-lint",
    opts = {
      linters_by_ft = {
        go = { "golangcilint" },
      },
    },
  },
}
