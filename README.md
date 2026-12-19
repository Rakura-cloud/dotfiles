# dotfiles

Arch Linux + Hyprland (Lua config) setup.

| Folder / file | Goes to |
|---|---|
| `hypr/`, `waybar/`, `swaync/`, `nwg-dock-hyprland/`, `ghostty/`, `nvim/` (LazyVim), `btop/`, `lazygit/`, `gtk-3.0/`, `gtk-4.0/`, `qt6ct/`, `vicinae/`, `tuios/` | `~/.config/<name>/` |
| `mimeapps.list` | `~/.config/mimeapps.list` |
| `.zshrc`, `.p10k.zsh` | `~/` |

Install (copies, backs nothing up):

```sh
for d in */; do cp -r "$d" ~/.config/; done
cp mimeapps.list ~/.config/; cp .zshrc .p10k.zsh ~/
```

Notes
- `colors.css` / `colors.conf` are symlinks to the dark or light variant; `hypr/scripts/theme-toggle.sh` switches them.
- GTK theme: Flat-Remix-GTK-Blue-Darkest (install it separately; `gtk-4.0/theme.css` and `assets` link into it).
- Wallpapers are not included; edit paths in `hypr/hyprpaper.conf`, `hypr/hyprlock.conf`.
