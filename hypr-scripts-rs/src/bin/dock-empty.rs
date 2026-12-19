//! Keep the dock visible while no window sits where the dock is (port of dock-empty.py)
use hypr_scripts::{hypr_json, hypr_socket, pids_named, runtime_dir, signal_named, take_lines};
use signal_hook::consts::{SIGUSR1, SIGUSR2};
use signal_hook::iterator::Signals;
use std::io::Read;
use std::os::unix::net::UnixStream;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use std::{fs, thread};

const DOCK: &str = "nwg-dock-hyprla"; // comm is cut at 15 characters
const SHOW: i32 = 36; // SIGRTMIN+2 / SIGRTMIN+3, see nwg-dock-hyprland -h
const HIDE: i32 = 37;
const EVENTS: [&str; 11] = [
    "workspace", "workspacev2", "focusedmon", "focusedmonv2", "openwindow", "closewindow",
    "movewindow", "movewindowv2", "activespecial", "activespecialv2", "changefloatingmode",
];
const HELD_MAX: Duration = Duration::from_secs(10); // SUPER counts as held at most this long
// approximate dock area, in logical px: a strip at the bottom edge, centred
const DOCK_HEIGHT: f64 = 52.0; // dock is 44 px tall plus a 6 px bottom margin
const DOCK_WIDTH: f64 = 260.0;

enum Ev {
    Hypr(bool), // data arrived; true when a relevant event is in it
    Hold(bool), // SUPER pressed (SIGUSR2) / released (SIGUSR1)
    Closed,
}

/// True when no window on the focused workspace overlaps the dock area.
fn workspace_empty() -> Option<bool> {
    let mons = hypr_json("monitors")?;
    let clients = hypr_json("clients")?;
    let mon = mons.as_array()?.iter().find(|m| m["focused"] == true)?;
    let special = mon["specialWorkspace"]["id"].as_i64().unwrap_or(0);
    let ws = if special != 0 { special } else { mon["activeWorkspace"]["id"].as_i64()? };
    let scale = mon["scale"].as_f64().filter(|s| *s != 0.0).unwrap_or(1.0);
    let (mx, my) = (mon["x"].as_f64()?, mon["y"].as_f64()?);
    let (mw, mh) = (mon["width"].as_f64()? / scale, mon["height"].as_f64()? / scale);
    let (left, right) = (mx + (mw - DOCK_WIDTH) / 2.0, mx + (mw + DOCK_WIDTH) / 2.0);
    let top = my + mh - DOCK_HEIGHT;
    for c in clients.as_array()? {
        if c["workspace"]["id"] != ws || c["mapped"] != true || c["hidden"] == true {
            continue;
        }
        let (x, y) = (c["at"][0].as_f64()?, c["at"][1].as_f64()?);
        let (w, h) = (c["size"][0].as_f64()?, c["size"][1].as_f64()?);
        if x < right && x + w > left && y + h > top && y < my + mh {
            return Some(false);
        }
    }
    Some(true)
}

fn dock_visible() -> bool {
    let Some(layers) = hypr_json("layers") else { return true };
    layers.as_object().is_some_and(|mons| {
        mons.values().any(|m| {
            m["levels"].as_object().is_some_and(|lv| {
                lv.values().filter_map(|l| l.as_array()).flatten().any(|l| l["namespace"] == "nwg-dock")
            })
        })
    })
}

fn main() {
    let (tx, rx) = mpsc::channel();

    // SIGUSR2 (SUPER pressed) pauses updates, SIGUSR1 (SUPER released) resumes them
    let mut signals = Signals::new([SIGUSR1, SIGUSR2]).expect("signals");
    let stx = tx.clone();
    thread::spawn(move || {
        for s in signals.forever() {
            let _ = stx.send(Ev::Hold(s == SIGUSR2));
        }
    });

    let _ = fs::write(runtime_dir().join("dock-empty.pid"), std::process::id().to_string());
    let mut sock = UnixStream::connect(hypr_socket(".socket2.sock").expect("HYPRLAND_INSTANCE_SIGNATURE")).expect("socket2");
    thread::spawn(move || {
        let (mut buf, mut chunk) = (Vec::new(), [0u8; 4096]);
        loop {
            match sock.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
            let relevant = take_lines(&mut buf).iter().any(|l| {
                let name = l.split(|&b| b == b'>').next().unwrap_or(&[]);
                EVENTS.iter().any(|e| e.as_bytes() == name)
            });
            if tx.send(Ev::Hypr(relevant)).is_err() {
                return;
            }
        }
        let _ = tx.send(Ev::Closed);
    });

    let mut held = false; // SUPER is down: the user asked to see the dock, leave it alone
    let mut held_since = Instant::now();
    // always resend: the dock also hides itself when the pointer leaves it
    let update = |held: bool| {
        if !held {
            if let Some(empty) = workspace_empty() {
                signal_named(DOCK, if empty { SHOW } else { HIDE });
            }
        }
    };

    // the dock may still be starting at login, so retry the first update
    for _ in 0..20 {
        if !pids_named(DOCK).is_empty() {
            break;
        }
        thread::sleep(Duration::from_millis(500));
    }
    thread::sleep(Duration::from_millis(500));
    update(held);

    loop {
        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(Ev::Hypr(true)) => update(held),
            Ok(Ev::Hypr(false)) => {}
            Ok(Ev::Hold(h)) => {
                held = h;
                held_since = Instant::now();
                update(held);
            }
            Ok(Ev::Closed) | Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // failsafe: a missed SUPER release (e.g. SUPER + TAB) must not leave it stuck
                if held && held_since.elapsed() > HELD_MAX {
                    held = false;
                    update(held);
                }
                // wake up every second to bring the dock back if it hid itself
                if !held && workspace_empty() == Some(true) && !dock_visible() {
                    signal_named(DOCK, SHOW);
                }
            }
        }
    }
}
