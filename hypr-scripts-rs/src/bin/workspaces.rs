//! Workspace buttons for waybar (port of workspaces.py): `watch` | `show N`
use hypr_scripts::{hypr_json, hypr_socket, runtime_dir, signal_named, take_lines};
use serde_json::{json, Value};
use std::io::Read;
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::time::Duration;
use std::{fs, process};

const SIGNAL: i32 = 9; // "signal" of the custom/ws modules
const ALWAYS: i64 = 5;
const EVENTS: [&str; 10] = [
    "workspace", "createworkspace", "destroyworkspace", "openwindow", "closewindow",
    "movewindow", "focusedmon", "moveworkspace", "monitoradded", "monitorremoved",
];

#[derive(PartialEq)]
struct State {
    active: i64,
    used: Vec<i64>,
}

fn read_state() -> Option<State> {
    let mut active = 1;
    for m in hypr_json("monitors")?.as_array()? {
        if m["focused"] == true {
            active = m["activeWorkspace"]["id"].as_i64()?;
        }
    }
    let mut used: Vec<i64> = hypr_json("workspaces")?
        .as_array()?
        .iter()
        .filter(|w| w["windows"].as_i64().unwrap_or(0) > 0)
        .filter_map(|w| w["id"].as_i64())
        .filter(|&id| id > 0)
        .collect();
    used.sort();
    Some(State { active, used })
}

fn state_file() -> std::path::PathBuf {
    runtime_dir().join("waybar-workspaces.json")
}

fn write_state(s: &State) {
    let tmp = state_file().with_extension("json.tmp");
    if fs::write(&tmp, json!({"active": s.active, "used": s.used}).to_string()).is_ok() {
        let _ = fs::rename(tmp, state_file());
    }
}

fn watch() {
    let lock = fs::File::create(runtime_dir().join("waybar-workspaces.lock")).expect("lock file");
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return; // already running
    }
    let mut sock = UnixStream::connect(hypr_socket(".socket2.sock").expect("HYPRLAND_INSTANCE_SIGNATURE")).expect("socket2");
    let mut last = None;
    let (mut buf, mut chunk) = (Vec::new(), [0u8; 4096]);
    loop {
        if let Some(state) = read_state() {
            if last.as_ref() != Some(&state) {
                write_state(&state);
                signal_named("waybar", libc::SIGRTMIN() + SIGNAL);
                last = Some(state);
            }
        }
        // wait for a relevant event, then let a burst of them finish
        sock.set_read_timeout(None).ok();
        let mut relevant = false;
        while !relevant {
            match sock.read(&mut chunk) {
                Ok(0) | Err(_) => return, // Hyprland is gone
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
            }
            relevant = take_lines(&mut buf).iter().any(|l| {
                let name = String::from_utf8_lossy(l.split(|&b| b == b'>').next().unwrap_or(&[])).into_owned();
                EVENTS.contains(&name.strip_suffix("v2").unwrap_or(&name))
            });
        }
        sock.set_read_timeout(Some(Duration::from_millis(30))).ok();
        loop {
            match sock.read(&mut chunk) {
                Ok(0) => return,
                Ok(n) => {
                    buf.extend_from_slice(&chunk[..n]);
                    take_lines(&mut buf);
                }
                Err(_) => break, // quiet for 30 ms
            }
        }
    }
}

fn show(n: i64) {
    let state: Value = fs::read_to_string(state_file())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .or_else(|| read_state().map(|s| json!({"active": s.active, "used": s.used})))
        .unwrap_or_else(|| json!({"active": 1, "used": []}));
    let used = state["used"].as_array().is_some_and(|u| u.iter().any(|v| v == n));
    let class = if state["active"] == n {
        "active"
    } else if used {
        "used"
    } else if n <= ALWAYS {
        "empty"
    } else {
        println!("{}", json!({"text": "", "class": "hidden"}));
        return;
    };
    println!("{}", json!({"text": n.to_string(), "class": class}));
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        ["watch"] => watch(),
        ["show", n] if n.parse::<i64>().is_ok() => show(n.parse().unwrap()),
        _ => {
            eprintln!("usage: workspaces watch | show N");
            process::exit(1);
        }
    }
}
