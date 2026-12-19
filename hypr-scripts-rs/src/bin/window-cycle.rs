//! SUPER+TAB / SUPER+SHIFT+TAB: cycle focus through the windows (port of window-cycle.py)
use hypr_scripts::{dispatch, hypr_json, runtime_dir};
use serde_json::Value;
use std::fs;

fn clients() -> Vec<Value> {
    hypr_json("clients").and_then(|v| v.as_array().cloned()).unwrap_or_default()
}

fn maximize(address: &str, on: bool) {
    let action = if on { "set" } else { "unset" };
    dispatch(&format!(
        r#"hl.dsp.window.fullscreen({{ mode = "maximized", action = "{action}", window = "address:{address}" }})"#
    ));
}

fn main() {
    let forward = std::env::args().nth(1).as_deref() != Some("prev");
    let state = runtime_dir().join("window-cycle.addr");

    // undo the maximize from the previous cycle
    let old = fs::read_to_string(&state).map(|s| s.trim().to_string()).unwrap_or_default();
    let _ = fs::remove_file(&state);
    if !old.is_empty() && clients().iter().any(|c| c["address"] == old.as_str() && c["fullscreen"] == 1) {
        maximize(&old, false);
    }

    dispatch(&format!("hl.dsp.window.cycle_next({{ next = {forward} }})"));

    let Some(active) = hypr_json("activewindow") else { return };
    if active["floating"].as_bool().unwrap_or(false) {
        dispatch(r#"hl.dsp.window.alter_zorder({ mode = "top" })"#);
    } else if let (Some(ws), Some(addr)) = (active["workspace"]["id"].as_i64(), active["address"].as_str()) {
        let floating_open = clients().iter().any(|c| {
            c["floating"] == true && c["mapped"] == true && c["hidden"] == false && c["workspace"]["id"] == ws
        });
        if floating_open {
            maximize(addr, true);
            let _ = fs::write(&state, addr);
        }
    }
}
