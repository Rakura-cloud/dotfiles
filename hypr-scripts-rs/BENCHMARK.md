# Python vs Rust: hypr scripts benchmark

Machine: 8 cores, Python 3.14.10, Rust 1.100 (release, opt-level s, LTO). Same machine, same session, interleaved runs; other apps were running, so treat small differences as noise.

## One-shot scripts (median per run)

| script | CPU py | CPU rs | CPU x | peak RSS py | peak RSS rs | wall py | wall rs |
|---|---|---|---|---|---|---|---|
| agent-activity | 87.9 ms | 36.6 ms | 2x | 10.2 MB | 2.4 MB | 2089.4 ms | 2037.5 ms |
| workspaces show 4 | 37.3 ms | 0.9 ms | 44x | 12.8 MB | 2.3 MB | 37.7 ms | 0.9 ms |
| media-status cover | 75.6 ms | 7.1 ms | 11x | 21.2 MB | 6.5 MB | 76.4 ms | 7.2 ms |
| media-status spacer | 75.3 ms | 6.9 ms | 11x | 21.2 MB | 6.5 MB | 76.0 ms | 7.2 ms |
| media-status bell-spacer | 72.8 ms | 4.6 ms | 16x | 21.3 MB | 9.7 MB | 73.4 ms | 4.7 ms |
| weather (cached) | 62.8 ms | 1.0 ms | 64x | 20.4 MB | 3.0 MB | 63.4 ms | 1.1 ms |
| weather (cold: 2 HTTPS calls) | 135.1 ms | 70.7 ms | 2x | 25.1 MB | 6.1 MB | 287.1 ms | 232.4 ms |
| dock-app 99 (no-op) | 36.8 ms | 0.8 ms | 43x | 12.6 MB | 2.1 MB | 37.2 ms | 0.9 ms |
| dock-app 1 (focus ardia) | 48.9 ms | 1.0 ms | 47x | 12.9 MB | 2.3 MB | 49.6 ms | 1.4 ms |
| window-cycle next | 53.0 ms | 1.0 ms | 51x | 12.7 MB | 2.3 MB | 53.6 ms | 1.5 ms |
| window-cycle prev | 52.1 ms | 1.0 ms | 51x | 12.7 MB | 2.2 MB | 52.7 ms | 1.4 ms |

CPU = user+sys of the script and every child it waited for (python spawns hyprctl; rust talks to the Hyprland socket directly). Peak RSS is of the script process tree's largest member. n = 40 runs (agent-activity 5, window-cycle 20, dock-app focus 15, weather cold 4).

## Daemons (90 s, identical event stream, 6 workspace flips)

| daemon | CPU py | CPU rs | CPU x | RSS py | RSS rs |
|---|---|---|---|---|---|
| workspaces watch | 0.75 s (0.83%) | 0.07 s (0.08%) | 11x | 13.4 MB | 2.3 MB |
| dock-empty | 4.28 s (4.76%) | 0.21 s (0.23%) | 20x | 13.2 MB | 2.5 MB |

Daemon CPU includes waited-for children (hyprctl, pkill); RSS is the daemon process alone.

## GUI scripts

Startup of the two overlays (open, sit 1.5 s after it is visible; median of 5; CPU is the process alone):

| script | CPU py | CPU rs | peak RSS py | peak RSS rs | time to visible* py | rs |
|---|---|---|---|---|---|---|
| power-menu | 1050 ms | 880 ms | 96.2 MB | 72.8 MB | 1085 ms | 915 ms |
| snip | 1420 ms | 1160 ms | 107.6 MB | 83.2 MB | 1492 ms | 1213 ms |

*polled every 50 ms. Most of the cost is GTK 4 itself (theme parsing, Wayland setup), so the gain is modest.

Resident daemons (Python and Rust side by side, same stimuli; CPU includes waited-for children like hyprctl/playerctl):

| daemon | phase | CPU py | CPU rs | RSS py | RSS rs |
|---|---|---|---|---|---|
| dock-numbers | idle (30 s) | 0.02 s | 0.00 s | 48.5 MB | 28.4 MB |
| dock-numbers | 20 show/hide cycles (30 s) | 0.44 s | 0.05 s | 58.5 MB | 33.4 MB |
| dock-numbers | idle again (15 s) | 0.00 s | 0.00 s | 58.5 MB | 33.4 MB |
| media-widget | idle (pointer away) (45 s) | 12.48 s | 0.18 s | 58.4 MB | 29.2 MB |
| media-widget | card open, player live (21 s) | 7.39 s | 2.65 s | 64.7 MB | 36.2 MB |
| media-widget | idle again (15 s) | 2.33 s | 0.03 s | 64.7 MB | 36.2 MB |

The Python media-widget polls the pointer by starting hyprctl every 120 ms, even when idle. Your live instance has used 15% of a core on average since login (946 s own + 10541 s in hyprctl children over 21.3 h). The Rust version reads Hyprland's socket instead: 0.18 s per 45 s idle (0.4%).

## How the GUI ports were checked

- power-menu, dock-numbers, media-widget, snip: live screenshots side by side (screenshots/), same layout and styling; open/close on signal or hover; clean exit.
- snip: crop, clamping, record-region and window hit-test are unit tests (cargo test in gtk4/). Mouse drag/click could not be driven (no input injection without root), so the interactive path is untested.

## Not covered

- media-status toggle/cover/spacer were only run with no player active; the playerctl path with a live player was not exercised.
- dock-app's launch path (gio launch) and window-cycle's maximize branch (needs floating windows) were not exercised.
- Nothing is switched over: autostart.lua, keybindings.lua and waybar still call the .py files.
