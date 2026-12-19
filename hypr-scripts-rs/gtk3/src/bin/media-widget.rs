//! Media controls popup, opened from the waybar media module (port of media-widget.py).
//! Resident; polls the pointer and opens a card under the bar while it hovers the media
//! modules or the card; closes shortly after it leaves.
use gtk::glib::{self, ControlFlow, Propagation};
use gtk::pango::EllipsizeMode;
use gtk::prelude::*;
use gtk_layer_shell::{Edge, Layer, LayerShell};
use hypr_scripts::media::{app_name, clock, cover_path, focus_app, pick_player, playerctl};
use hypr_scripts::{home, hypr_json, runtime_dir};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const MARGIN_TOP: i32 = 2; // gap below waybar
const BAR_H: f64 = 30.0;
const TRIGGER: (f64, f64) = (125.0, 60.0); // hover area: pixels left of the screen centre (far, near)
const ART: i32 = 56;
const CARD_W: f64 = 290.0;

const STYLE: &str = r#"
window { background: transparent; }
#card {
    background: @card;
    border: 1px solid alpha(@fg, 0.15);
    border-radius: 14px;
    padding: 10px 12px;
}
#art { border-radius: 8px; }
#app { color: alpha(@fg, 0.55); font-size: 10px; letter-spacing: 1px; }
#title { color: @fg; font-weight: bold; font-size: 13px; }
#artist { color: alpha(@fg, 0.65); font-size: 11px; }
#time { color: alpha(@fg, 0.6); font-size: 10px; }
scale trough { background: alpha(@fg, 0.15); min-height: 4px; border-radius: 2px; border: none; }
scale highlight { background: @fg; border-radius: 2px; border: none; }
scale slider { min-width: 0; min-height: 0; background: none; border: none; box-shadow: none; }
button {
    background: none; border: none; box-shadow: none; color: @fg;
    padding: 2px 12px; min-width: 0; min-height: 0; border-radius: 10px;
    font-size: 16px;
}
button:hover { background: alpha(@fg, 0.12); }
#play { font-size: 19px; }
#goto { font-size: 13px; padding: 0 6px; color: alpha(@fg, 0.7); }
#goto:hover { color: @fg; }
"#;

struct Widgets {
    app: gtk::Label,
    art: gtk::Image,
    title: gtk::Label,
    artist: gtk::Label,
    seek: gtk::Scale,
    pos: gtk::Label,
    end: gtk::Label,
    play: gtk::Button,
}

struct St {
    left: i32,
    enter: u32,
    leave: u32,
    centre: f64,
    player: Option<String>,
    open: bool,
    art: Option<String>,
    dragging: bool,
    win: Option<gtk::Window>,
    w: Option<Rc<Widgets>>,
}
type Shared = Rc<RefCell<St>>;

fn player(st: &Shared) -> Option<String> {
    st.borrow().player.clone()
}

fn label(name: &str, xalign: f32) -> gtk::Label {
    let l = gtk::Label::new(None);
    l.set_xalign(xalign);
    l.set_widget_name(name);
    l
}

fn build(st: &Shared) -> (gtk::Window, Widgets) {
    let win = gtk::Window::new(gtk::WindowType::Toplevel);
    win.init_layer_shell();
    win.set_namespace("media-widget");
    win.set_layer(Layer::Top);
    win.set_anchor(Edge::Top, true);
    win.set_anchor(Edge::Left, true);
    win.set_layer_shell_margin(Edge::Left, st.borrow().left);
    win.set_layer_shell_margin(Edge::Top, MARGIN_TOP);
    win.set_app_paintable(true);

    let card = gtk::Box::new(gtk::Orientation::Vertical, 6);
    card.set_widget_name("card");
    card.set_size_request(CARD_W as i32 - 2, -1);

    let header = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let app = label("app", 0.0);
    let goto = gtk::Button::with_label("\u{f0054}");
    goto.set_widget_name("goto");
    goto.set_relief(gtk::ReliefStyle::None);
    goto.set_tooltip_text(Some("Go to app"));
    let s = st.clone();
    goto.connect_clicked(move |_| {
        if let Some(p) = player(&s) {
            focus_app(&p);
        }
    });
    header.pack_start(&app, true, true, 0);
    header.pack_start(&goto, false, false, 0);
    card.pack_start(&header, false, false, 0);

    let top = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let art = gtk::Image::new();
    art.set_widget_name("art");
    art.set_size_request(ART, ART);
    let text = gtk::Box::new(gtk::Orientation::Vertical, 2);
    text.set_valign(gtk::Align::Center);
    let title = label("title", 0.0);
    title.set_ellipsize(EllipsizeMode::End);
    title.set_max_width_chars(20);
    let artist = label("artist", 0.0);
    artist.set_ellipsize(EllipsizeMode::End);
    artist.set_max_width_chars(24);
    text.pack_start(&title, false, false, 0);
    text.pack_start(&artist, false, false, 0);
    top.pack_start(&art, false, false, 0);
    top.pack_start(&text, true, true, 0);
    card.pack_start(&top, false, false, 0);

    let seek = gtk::Scale::with_range(gtk::Orientation::Horizontal, 0.0, 1.0, 1.0);
    seek.set_draw_value(false);
    let s = st.clone();
    seek.connect_button_press_event(move |_, _| {
        s.borrow_mut().dragging = true;
        Propagation::Proceed
    });
    let s = st.clone();
    seek.connect_button_release_event(move |seek, _| {
        s.borrow_mut().dragging = false;
        if let Some(p) = player(&s) {
            playerctl(&["-p", &p, "position", &seek.value().to_string()]);
        }
        Propagation::Proceed
    });
    let times = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    let pos = label("time", 0.0);
    let end = label("time", 1.0);
    times.pack_start(&pos, true, true, 0);
    times.pack_start(&end, true, true, 0);
    let bar = gtk::Box::new(gtk::Orientation::Vertical, 2);
    bar.pack_start(&seek, false, false, 0);
    bar.pack_start(&times, false, false, 0);
    card.pack_start(&bar, false, false, 0);

    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    buttons.set_halign(gtk::Align::Center);
    let button = |text: &str, cmd: &'static str, name: Option<&str>| {
        let b = gtk::Button::with_label(text);
        if let Some(n) = name {
            b.set_widget_name(n);
        }
        b.set_relief(gtk::ReliefStyle::None);
        let s = st.clone();
        b.connect_clicked(move |_| {
            if let Some(p) = player(&s) {
                playerctl(&["-p", &p, cmd]);
            }
        });
        buttons.pack_start(&b, false, false, 0);
        b
    };
    button("\u{f04ae}", "previous", None);
    let play = button("\u{f03e4}", "play-pause", Some("play"));
    button("\u{f04ad}", "next", None);
    card.pack_start(&buttons, false, false, 0);

    win.add(&card);
    (win, Widgets { app, art, title, artist, seek, pos, end, play })
}

fn close(st: &Shared) {
    let win = {
        let mut s = st.borrow_mut();
        s.w = None;
        s.win.take()
    };
    if let Some(w) = win {
        w.close();
    }
}

fn tick(st: &Shared) {
    if !st.borrow().open {
        return;
    }
    let Some((name, status)) = pick_player() else {
        {
            let mut s = st.borrow_mut();
            s.open = false;
            s.player = None;
        }
        close(st);
        return;
    };
    st.borrow_mut().player = Some(name.clone());
    if st.borrow().win.is_none() {
        let (win, w) = build(st);
        win.show_all();
        let mut s = st.borrow_mut();
        s.art = None;
        s.win = Some(win);
        s.w = Some(Rc::new(w));
    }
    let Some(w) = st.borrow().w.clone() else { return };

    let raw = playerctl(&["-p", &name, "metadata", "--format", "{{title}}\t{{artist}}\t{{mpris:length}}\t{{mpris:artUrl}}"]);
    let mut meta: Vec<&str> = raw.split('\t').collect();
    meta.resize(4, "");
    w.app.set_text(&app_name(&name).to_uppercase());
    w.title.set_text(if meta[0].is_empty() { &name } else { meta[0] });
    w.artist.set_text(meta[1]);
    w.play.set_label(if status == "Playing" { "\u{f03e4}" } else { "\u{f040a}" });
    let length = meta[2].parse::<f64>().map_or(0.0, |l| l / 1e6);
    let pos = playerctl(&["-p", &name, "position"]).parse::<f64>().unwrap_or(0.0);
    w.seek.set_sensitive(length > 0.0);
    if length > 0.0 {
        w.seek.set_range(0.0, length);
        if !st.borrow().dragging {
            w.seek.set_value(pos);
        }
    }
    w.pos.set_text(&clock(pos));
    w.end.set_text(&if length > 0.0 { clock(length) } else { String::new() });
    if st.borrow().art.as_deref() != Some(meta[3]) {
        st.borrow_mut().art = Some(meta[3].to_string());
        let pix = cover_path(meta[3])
            .and_then(|p| gtk::gdk_pixbuf::Pixbuf::from_file_at_scale(p, ART, ART, true).ok());
        match pix {
            Some(p) => w.art.set_from_pixbuf(Some(&p)),
            None => w.art.clear(),
        }
    }
}

/// (x, y, monitor centre) of the pointer in logical px; the centre is None when far from the bar.
fn pointer() -> Option<(f64, f64, Option<f64>)> {
    let pos = hypr_json("cursorpos")?;
    let (x, y) = (pos["x"].as_f64()?, pos["y"].as_f64()?);
    if y > BAR_H + 400.0 {
        return Some((x, y, None)); // nowhere near the bar or the card
    }
    let mons = hypr_json("monitors")?;
    let m = mons.as_array()?.iter().find(|m| m["focused"] == true)?;
    let scale = m["scale"].as_f64().filter(|s| *s != 0.0).unwrap_or(1.0);
    Some((x - m["x"].as_f64()?, y - m["y"].as_f64()?, Some(m["width"].as_f64()? / scale / 2.0)))
}

/// Open the card while the pointer is over the bar's media modules or the card.
fn hover(st: &Shared) {
    let (mut over_trigger, mut over_card) = (false, false);
    if let Some((x, y, Some(centre))) = pointer() {
        // media modules sit just left of the (centred) clock
        over_trigger = y < BAR_H && centre - TRIGGER.0 < x && x < centre - TRIGGER.1;
        if let Some(win) = st.borrow().win.as_ref() {
            let left = st.borrow().left as f64;
            let height = (win.allocated_height() + MARGIN_TOP) as f64;
            over_card = left < x && x < left + CARD_W && 0.0 <= y && y < BAR_H + height;
        }
        st.borrow_mut().centre = centre;
    }
    let open = st.borrow().open;
    if over_trigger && !open {
        let ready = {
            let mut s = st.borrow_mut();
            s.enter += 1;
            s.enter >= 2
        };
        if ready {
            {
                let mut s = st.borrow_mut();
                s.open = true;
                s.left = (s.centre - (TRIGGER.0 + TRIGGER.1) / 2.0 - CARD_W / 2.0).max(8.0) as i32;
            }
            tick(st);
        }
    } else if !over_trigger {
        st.borrow_mut().enter = 0;
    }
    if st.borrow().open {
        let leave = {
            let mut s = st.borrow_mut();
            s.leave = if over_trigger || over_card { 0 } else { s.leave + 1 };
            s.leave
        };
        if leave >= 3 {
            st.borrow_mut().open = false;
            close(st);
        }
    }
}

fn main() {
    gtk::init().expect("gtk init");
    let colors = std::fs::read_to_string(home().join(".config/nwg-dock-hyprland/colors.css"))
        .unwrap_or_else(|_| "@define-color fg #ffffff; @define-color bg #0d0d0d;".into());
    // the dock's @bg is translucent; the card should be solid
    let solid = colors
        .split("@define-color bg ")
        .nth(1)
        .and_then(|r| {
            let inner = r.strip_prefix("rgba(").or_else(|| r.strip_prefix("rgb("))?;
            let v: Vec<&str> = inner.split(',').take(3).map(str::trim).collect();
            (v.len() == 3 && v.iter().all(|n| n.parse::<u32>().is_ok())).then(|| format!("rgb({}, {}, {})", v[0], v[1], v[2]))
        })
        .unwrap_or_else(|| "#0d0d0d".into());
    let provider = gtk::CssProvider::new();
    let _ = provider.load_from_data(format!("{colors}@define-color card {solid};{STYLE}").as_bytes());
    gtk::StyleContext::add_provider_for_screen(
        &gtk::gdk::Screen::default().unwrap(), &provider, gtk::STYLE_PROVIDER_PRIORITY_USER);

    let st: Shared = Rc::new(RefCell::new(St {
        left: 8, enter: 0, leave: 0, centre: 800.0, player: None, open: false, art: None,
        dragging: false, win: None, w: None,
    }));
    let _ = std::fs::write(runtime_dir().join("media-widget.pid"), std::process::id().to_string());
    let s = st.clone();
    glib::timeout_add_local(Duration::from_millis(500), move || {
        tick(&s);
        ControlFlow::Continue
    });
    let s = st.clone();
    glib::timeout_add_local(Duration::from_millis(120), move || {
        hover(&s);
        ControlFlow::Continue
    });
    gtk::main();
}
