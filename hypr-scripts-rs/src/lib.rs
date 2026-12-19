//! Shared helpers for the Rust ports of ~/.config/hypr/scripts/*.py
pub mod codes;

use serde_json::Value;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;
use wait_timeout::ChildExt;

pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).unwrap_or_else(|| "/tmp".into())
}

pub fn home() -> PathBuf {
    std::env::var_os("HOME").map(PathBuf::from).unwrap_or_default()
}

pub fn hypr_socket(name: &str) -> Option<PathBuf> {
    let sig = std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok()?;
    Some(runtime_dir().join("hypr").join(sig).join(name))
}

/// Raw request on Hyprland's command socket ("j/clients", "/dispatch ..."), what hyprctl sends.
/// Falls back to running hyprctl when the socket is not reachable.
pub fn hypr_request(cmd: &str) -> Option<String> {
    let direct = (|| {
        let mut s = UnixStream::connect(hypr_socket(".socket.sock")?).ok()?;
        s.set_read_timeout(Some(Duration::from_secs(2))).ok()?;
        s.write_all(cmd.as_bytes()).ok()?;
        let mut out = String::new();
        s.read_to_string(&mut out).ok()?;
        Some(out)
    })();
    direct.or_else(|| {
        let args: Vec<&str> = match cmd.strip_prefix("j/") {
            Some(what) => vec!["-j", what],
            None => cmd.strip_prefix("/dispatch ").map(|a| vec!["dispatch", a]).unwrap_or_default(),
        };
        run_timeout("hyprctl", &args, 2)
    })
}

/// `hyprctl -j <what>` as JSON.
pub fn hypr_json(what: &str) -> Option<Value> {
    serde_json::from_str(&hypr_request(&format!("j/{what}"))?).ok()
}

pub fn dispatch(arg: &str) {
    hypr_request(&format!("/dispatch {arg}"));
}

/// stdout of a command (trimmed), or None when it cannot run or exceeds `secs`.
pub fn run_timeout(cmd: &str, args: &[&str], secs: u64) -> Option<String> {
    let mut child = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    if child.wait_timeout(Duration::from_secs(secs)).ok()?.is_none() {
        let _ = child.kill();
        let _ = child.wait();
        return None;
    }
    let mut out = String::new();
    child.stdout.take()?.read_to_string(&mut out).ok()?;
    Some(out.trim().to_string())
}

/// pids of processes whose comm is exactly `name` (what `pkill -x` matches)
pub fn pids_named(name: &str) -> Vec<i32> {
    let Ok(dir) = std::fs::read_dir("/proc") else { return vec![] };
    dir.flatten()
        .filter_map(|e| e.file_name().to_str()?.parse::<i32>().ok())
        .filter(|pid| {
            std::fs::read_to_string(format!("/proc/{pid}/comm")).is_ok_and(|c| c.trim_end() == name)
        })
        .collect()
}

/// `pkill -<sig> -x <name>`
pub fn signal_named(name: &str, sig: i32) {
    for pid in pids_named(name) {
        unsafe { libc::kill(pid, sig) };
    }
}

/// Splits a growing buffer into complete lines, keeping the unfinished tail.
pub fn take_lines(buf: &mut Vec<u8>) -> Vec<Vec<u8>> {
    let mut lines = Vec::new();
    while let Some(i) = buf.iter().position(|&b| b == b'\n') {
        lines.push(buf.drain(..=i).take(i).collect());
    }
    lines
}

// ------------------------------------------------------------ media (media_common.py)

pub mod media {
    use super::*;
    use sha1::{Digest, Sha1};
    use std::time::{SystemTime, UNIX_EPOCH};

    const PAUSE_GRACE: f64 = 30.0;

    fn cache_dir() -> PathBuf {
        home().join(".cache/media-widget")
    }

    fn now() -> f64 {
        SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
    }

    pub fn playerctl(args: &[&str]) -> String {
        run_timeout("playerctl", args, 2).unwrap_or_default()
    }

    /// (name, status) of the player to show: a playing one, else one paused
    /// less than PAUSE_GRACE seconds ago.
    pub fn pick_player() -> Option<(String, String)> {
        let stamp = cache_dir().join("last-playing");
        let mut paused = None;
        for name in playerctl(&["-l"]).lines() {
            let status = playerctl(&["-p", name, "status"]);
            if status == "Playing" {
                let _ = std::fs::create_dir_all(cache_dir());
                let _ = std::fs::write(&stamp, now().to_string());
                return Some((name.to_string(), status));
            }
            if status == "Paused" && paused.is_none() {
                paused = Some((name.to_string(), status));
            }
        }
        let last = std::fs::read_to_string(&stamp).ok().and_then(|s| s.trim().parse().ok()).unwrap_or(0.0);
        if paused.is_some() && now() - last < PAUSE_GRACE {
            return paused;
        }
        None
    }

    /// Local file for an mpris:artUrl (file:// or http(s)://, cached).
    pub fn cover_path(url: &str) -> Option<String> {
        if let Some(p) = url.strip_prefix("file://") {
            return Some(p.to_string());
        }
        if !url.starts_with("http") {
            return None;
        }
        std::fs::create_dir_all(cache_dir()).ok()?;
        let hash: String = Sha1::digest(url.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
        let path = cache_dir().join(hash);
        if !path.exists() {
            let agent: ureq::Agent = ureq::Agent::config_builder()
                .timeout_global(Some(Duration::from_secs(3)))
                .build()
                .into();
            let bytes = agent.get(url).call().ok()?.body_mut().read_to_vec().ok()?;
            std::fs::write(&path, bytes).ok()?;
        }
        Some(path.to_string_lossy().into_owned())
    }

    pub fn clock(seconds: f64) -> String {
        let secs = seconds as i64;
        let (h, rest) = (secs / 3600, secs % 3600);
        let (m, s) = (rest / 60, rest % 60);
        if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
    }

    /// A string property of org.mpris.MediaPlayer2 ("" when unavailable).
    pub fn mpris_prop(player: &str, prop: &str) -> String {
        let bus = format!("org.mpris.MediaPlayer2.{player}");
        let out = run_timeout(
            "busctl",
            &["--user", "get-property", &bus, "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2", prop],
            2,
        )
        .unwrap_or_default();
        out.strip_prefix("s \"").and_then(|o| o.strip_suffix('"')).unwrap_or("").to_string()
    }

    /// Python's str.title()
    fn title(s: &str) -> String {
        let mut prev_letter = false;
        s.chars()
            .map(|c| {
                let out: String = if prev_letter { c.to_lowercase().collect() } else { c.to_uppercase().collect() };
                prev_letter = c.is_alphabetic();
                out
            })
            .collect()
    }

    /// Display name of the app behind a player ("Mozilla zen" -> "Zen").
    pub fn app_name(player: &str) -> String {
        let mut name = mpris_prop(player, "Identity");
        if name.is_empty() {
            name = player.split(".instance").next().unwrap_or("").replace('_', " ");
        }
        title(name.strip_prefix("Mozilla ").unwrap_or(&name))
    }

    /// Focus the window of the app behind an mpris player; true if one was found.
    pub fn focus_app(player: &str) -> bool {
        // browsers all call themselves "firefox"; the desktop entry says which one
        let names: Vec<String> = [mpris_prop(player, "DesktopEntry"), player.split(".instance").next().unwrap_or("").to_string()]
            .into_iter()
            .filter(|n| !n.is_empty())
            .map(|n| n.to_lowercase())
            .collect();
        let Some(clients) = hypr_json("clients") else { return false };
        for c in clients.as_array().into_iter().flatten() {
            let cls = c["class"].as_str().unwrap_or("").to_lowercase();
            if c["mapped"] == true && !cls.is_empty() && names.iter().any(|n| n.contains(&cls) || cls.contains(n.as_str())) {
                dispatch(&format!(r#"hl.dsp.focus({{ window = "address:{}" }})"#, c["address"].as_str().unwrap_or("")));
                return true;
            }
        }
        false
    }
}
