//! Focus or launch the Nth pinned dock app (port of dock-app.py)
use hypr_scripts::{dispatch, hypr_json, home};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn find_desktop(app_id: &str) -> Option<PathBuf> {
    let h = home();
    [
        h.join(".local/share/applications"),
        h.join(".local/share/flatpak/exports/share/applications"),
        "/var/lib/flatpak/exports/share/applications".into(),
        "/usr/share/applications".into(),
    ]
    .into_iter()
    .map(|d| d.join(format!("{app_id}.desktop")))
    .find(|p| p.exists())
}

/// StartupWMClass of a desktop entry
fn wm_class(path: &PathBuf) -> Option<String> {
    let text = std::fs::read_to_string(path).ok()?;
    let mut in_entry = false;
    let mut found = None;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
        } else if in_entry {
            if let Some((k, v)) = line.split_once('=') {
                if k.trim() == "StartupWMClass" {
                    found = Some(v.trim().to_string());
                }
            }
        }
    }
    found
}

fn main() {
    let Some(n) = std::env::args().nth(1).and_then(|a| a.parse::<usize>().ok()) else {
        eprintln!("usage: dock-app N");
        std::process::exit(2);
    };
    let Ok(pinned) = std::fs::read_to_string(home().join(".cache/nwg-dock-pinned")) else { return };
    let apps: Vec<&str> = pinned.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if !(1..=apps.len()).contains(&n) {
        return;
    }
    let app_id = apps[n - 1];
    let desktop = find_desktop(app_id);
    let mut names = vec![app_id.to_lowercase()];
    if let Some(wc) = desktop.as_ref().and_then(wm_class) {
        names.push(wc.to_lowercase());
    }

    let clients = hypr_json("clients").and_then(|v| v.as_array().cloned()).unwrap_or_default();
    for c in &clients {
        let class = c["class"].as_str().unwrap_or("").to_lowercase();
        if c["mapped"] == true && names.contains(&class) {
            dispatch(&format!(r#"hl.dsp.focus({{ window = "address:{}" }})"#, c["address"].as_str().unwrap_or("")));
            return;
        }
    }
    if let Some(d) = desktop {
        let mut cmd = Command::new("gio");
        cmd.arg("launch").arg(d).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
        unsafe { cmd.pre_exec(|| { libc::setsid(); Ok(()) }) };
        let _ = cmd.spawn();
    }
}
