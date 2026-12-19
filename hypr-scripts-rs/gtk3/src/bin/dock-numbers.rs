//! Number badges above the pinned dock icons (port of dock-numbers.py)
//! dock-numbers run (daemon) | show (SIGUSR1) | hide (SIGUSR2)
use gtk::prelude::*;
use gtk_layer_shell::{Edge, Layer, LayerShell};
use hypr_scripts::{home, hypr_json, runtime_dir};
use std::cell::RefCell;
use std::rc::Rc;
use std::{fs, thread, time::Duration};

const DOCK_PAD: f64 = 4.0; // border + box padding on each side of the dock, px
const BADGE_H: i32 = 18;
const HELD_MAX: u32 = 10; // seconds the badges stay at most

const STYLE: &str = r#"
window { background: transparent; }
label {
    background: alpha(@bg, 0.9);
    color: @fg;
    border: 1px solid alpha(@fg, 0.25);
    border-radius: 6px;
    font-weight: bold;
    font-size: 11px;
    margin: 0 6px;
}
"#;

#[derive(Default)]
struct State {
    win: Option<gtk::Window>,
    timer: Option<gtk::glib::SourceId>,
    css: Option<gtk::CssProvider>,
    layer_cache: Option<(String, f64, f64, f64)>, // monitor, x, y, w
}
type Shared = Rc<RefCell<State>>;

fn pidfile() -> std::path::PathBuf {
    runtime_dir().join("dock-numbers.pid")
}

/// (monitor name, x, y, w) of the dock layer once the dock is on screen.
fn dock_layer() -> Option<(String, f64, f64, f64)> {
    let layers = hypr_json("layers")?;
    for (mon, v) in layers.as_object()? {
        for level in v["levels"].as_object()?.values() {
            for l in level.as_array()? {
                if l["namespace"] == "nwg-dock" {
                    return Some((mon.clone(), l["x"].as_f64()?, l["y"].as_f64()?, l["w"].as_f64()?));
                }
            }
        }
    }
    None
}

/// Dock slots: pinned apps plus running apps that are not pinned.
fn item_count(pinned: &[String]) -> usize {
    let Some(clients) = hypr_json("clients") else { return pinned.len() };
    let known: Vec<String> = pinned.iter().map(|p| p.to_lowercase()).collect();
    let mut extra: Vec<String> = clients
        .as_array()
        .into_iter()
        .flatten()
        .filter(|c| c["mapped"] == true)
        .filter_map(|c| c["class"].as_str().filter(|s| !s.is_empty()).map(str::to_lowercase))
        .filter(|c| !known.contains(c))
        .collect();
    extra.sort();
    extra.dedup();
    pinned.len() + extra.len()
}

fn hide(state: &Shared) {
    let (timer, win) = {
        let mut s = state.borrow_mut();
        (s.timer.take(), s.win.take())
    };
    if let Some(id) = timer {
        id.remove();
    }
    if let Some(w) = win {
        w.close();
    }
}

fn load_css(state: &Shared) {
    // colors.css is switched by the light/dark toggle, so reload per show
    let colors = fs::read_to_string(home().join(".config/nwg-dock-hyprland/colors.css"))
        .unwrap_or_else(|_| "@define-color fg #ffffff; @define-color bg #000000;".into());
    let mut s = state.borrow_mut();
    let provider = s.css.get_or_insert_with(|| {
        let p = gtk::CssProvider::new();
        gtk::StyleContext::add_provider_for_screen(
            &gtk::gdk::Screen::default().unwrap(), &p, gtk::STYLE_PROVIDER_PRIORITY_USER);
        p
    });
    let _ = provider.load_from_data(format!("{colors}{STYLE}").as_bytes());
}

fn show(state: &Shared) {
    hide(state);
    load_css(state);
    let pinned: Vec<String> = fs::read_to_string(home().join(".cache/nwg-dock-pinned"))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .take(9)
        .map(String::from)
        .collect();
    let mut found = dock_layer();
    for _ in 0..10 {
        // the dock may not be mapped yet
        if found.is_some() {
            break;
        }
        thread::sleep(Duration::from_millis(20));
        found = dock_layer();
    }
    if found.is_some() {
        state.borrow_mut().layer_cache = found.clone();
    }
    let Some((mon_name, lx, ly, lw)) = found.or_else(|| state.borrow().layer_cache.clone()) else { return };

    let total = item_count(&pinned).max(1) as f64;
    let slot = (lw - 2.0 * DOCK_PAD) / total;
    let mon_h = hypr_json("monitors")
        .and_then(|m| {
            let m = m.as_array()?.iter().find(|m| m["name"] == mon_name.as_str())?.clone();
            Some(m["height"].as_f64()? / m["scale"].as_f64().filter(|s| *s != 0.0).unwrap_or(1.0))
        })
        .unwrap_or(0.0);

    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.init_layer_shell();
    win.set_namespace("dock-numbers");
    win.set_layer(Layer::Overlay);
    win.set_anchor(Edge::Left, true);
    win.set_anchor(Edge::Bottom, true);
    win.set_layer_shell_margin(Edge::Left, (lx + DOCK_PAD) as i32);
    win.set_layer_shell_margin(Edge::Bottom, (mon_h - ly + 2.0) as i32);
    win.set_default_size((slot * pinned.len() as f64) as i32, BADGE_H);
    win.set_app_paintable(true);
    win.connect_realize(|w| {
        if let Some(gw) = w.window() {
            gw.input_shape_combine_region(&gtk::cairo::Region::create(), 0, 0);
        }
    });
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    row.set_homogeneous(true);
    for i in 0..pinned.len() {
        let label = gtk::Label::new(Some(&(i + 1).to_string()));
        label.set_size_request(slot as i32, BADGE_H);
        row.pack_start(&label, false, false, 0);
    }
    win.add(&row);
    win.show_all();

    // failsafe: a missed SUPER release (e.g. SUPER + TAB) must not leave it stuck
    let st = state.clone();
    let id = gtk::glib::timeout_add_seconds_local(HELD_MAX, move || {
        st.borrow_mut().timer = None;
        hide(&st);
        gtk::glib::ControlFlow::Break
    });
    let mut s = state.borrow_mut();
    s.win = Some(win);
    s.timer = Some(id);
}

fn run() {
    gtk::init().expect("gtk init");
    let _ = fs::write(pidfile(), std::process::id().to_string());
    let state: Shared = Rc::default();
    for (sig, f) in [(libc::SIGUSR1, show as fn(&Shared)), (libc::SIGUSR2, hide as fn(&Shared))] {
        let st = state.clone();
        gtk::glib::unix_signal_add_local(sig, move || {
            f(&st);
            gtk::glib::ControlFlow::Continue
        });
    }
    gtk::glib::unix_signal_add_local(libc::SIGTERM, || {
        gtk::main_quit();
        gtk::glib::ControlFlow::Break
    });
    gtk::main();
    let _ = fs::remove_file(pidfile());
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("run") => run(),
        Some(cmd @ ("show" | "hide")) => {
            let sig = if cmd == "show" { libc::SIGUSR1 } else { libc::SIGUSR2 };
            if let Some(pid) = fs::read_to_string(pidfile()).ok().and_then(|s| s.trim().parse::<i32>().ok()) {
                unsafe { libc::kill(pid, sig) };
            }
        }
        _ => {
            eprintln!("usage: dock-numbers run | show | hide");
            std::process::exit(2);
        }
    }
}
