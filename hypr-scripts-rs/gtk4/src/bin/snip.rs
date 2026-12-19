//! Snipping overlay (port of snip.py): freezes the focused monitor, dims it, shows a toolbar.
//! Prints for screenshot.sh:  shot <png> | save <png> | record <x,y wxh>
use cairo::{Context, FillRule, Format, ImageSurface};
use gtk4::prelude::*;
use gtk4::{gdk, glib, Align, Application, ApplicationWindow, Box as GBox, Button, DrawingArea, Orientation, ToggleButton};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use hypr_scripts::hypr_json;
use serde_json::{json, Value};
use std::cell::RefCell;
use std::path::PathBuf;
use std::process::Command;
use std::rc::Rc;

const CSS: &str = include_str!("../snip.css");
type Rect = (f64, f64, f64, f64);

struct Snip {
    frame: ImageSurface,
    px: f64, // physical px per logical px
    lw: i32,
    lh: i32,
    mx: i32,
    my: i32,
    windows: Vec<Rect>,
    state: Value, // remembered toolbar choices
    kind: &'static str,
    mode: &'static str,
    sel: Option<Rect>,
    hover: Option<Rect>,
    drag_start: (f64, f64),
    result: Option<String>,
}
type Shared = Rc<RefCell<Snip>>;

fn state_file() -> PathBuf {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| hypr_scripts::home().join(".local/state"))
        .join("snip.json")
}

fn save_state(state: &Value) {
    let f = state_file();
    let _ = std::fs::create_dir_all(f.parent().unwrap());
    let _ = std::fs::write(f, state.to_string());
}

fn rnd(v: f64) -> i32 {
    v.round_ties_even() as i32 // Python's round()
}

impl Snip {
    fn new(mon: &Value) -> Option<Snip> {
        let scale = mon["scale"].as_f64()?;
        let lw = rnd(mon["width"].as_f64()? / scale);
        let lh = rnd(mon["height"].as_f64()? / scale);
        let (mx, my) = (mon["x"].as_i64()? as i32, mon["y"].as_i64()? as i32);
        // frozen frame of the monitor, in physical pixels
        let png = Command::new("grim").args(["-o", mon["name"].as_str()?, "-"]).output().ok()?.stdout;
        let frame = ImageSurface::create_from_png(&mut &png[..]).ok()?;
        let px = frame.width() as f64 / lw as f64;

        let ws = mon["activeWorkspace"]["id"].as_i64()?;
        let mut wins: Vec<Value> = hypr_json("clients")?
            .as_array()?
            .iter()
            .filter(|c| c["mapped"] == true && c["hidden"] == false && c["workspace"]["id"] == ws)
            .cloned()
            .collect();
        // topmost first
        wins.sort_by_key(|c| (c["floating"] != true, c["focusHistoryID"].as_i64().unwrap_or(0)));
        let windows = wins
            .iter()
            .filter_map(|c| {
                Some((c["at"][0].as_f64()? - mx as f64, c["at"][1].as_f64()? - my as f64, c["size"][0].as_f64()?, c["size"][1].as_f64()?))
            })
            .collect();

        let mut state = json!({"annotate": true});
        if let Some(Value::Object(saved)) = std::fs::read_to_string(state_file()).ok().and_then(|s| serde_json::from_str(&s).ok()) {
            for (k, v) in saved {
                state[k] = v;
            }
        }
        Some(Snip { frame, px, lw, lh, mx, my, windows, state, kind: "photo", mode: "area", sel: None, hover: None, drag_start: (0.0, 0.0), result: None })
    }

    fn window_at(&self, x: f64, y: f64) -> Option<Rect> {
        self.windows.iter().copied().find(|&(wx, wy, ww, wh)| wx <= x && x < wx + ww && wy <= y && y < wy + wh)
    }

    fn draw(&self, cr: &Context, w: f64, h: f64) {
        let _ = cr.save();
        cr.scale(1.0 / self.px, 1.0 / self.px);
        let _ = cr.set_source_surface(&self.frame, 0.0, 0.0);
        let _ = cr.paint();
        let _ = cr.restore();

        // dim everything except the selection / hovered window / whole screen
        let hole = if self.mode == "screen" {
            Some((0.0, 0.0, w, h))
        } else {
            self.sel.or(if self.mode == "window" { self.hover } else { None })
        };
        cr.set_source_rgba(0.0, 0.0, 0.0, 0.45);
        cr.set_fill_rule(FillRule::EvenOdd);
        cr.rectangle(0.0, 0.0, w, h);
        if let Some((x, y, rw, rh)) = hole {
            cr.rectangle(x, y, rw, rh);
        }
        let _ = cr.fill();
        if let (Some((x, y, rw, rh)), true) = (hole, self.mode != "screen") {
            cr.set_source_rgba(1.0, 1.0, 1.0, 0.9);
            cr.set_line_width(2.0);
            cr.rectangle(x, y, rw, rh);
            let _ = cr.stroke();
        }
    }

    /// Crop `rect` out of the frozen frame (photo) or describe the region (video).
    fn finish(&mut self, rect: Rect) {
        let (mut x, mut y, mut w, mut h) = (rnd(rect.0), rnd(rect.1), rnd(rect.2), rnd(rect.3));
        // clamp to the monitor
        x = x.max(0);
        y = y.max(0);
        w = w.min(self.lw - x);
        h = h.min(self.lh - y);
        if self.kind == "photo" {
            let p = self.px;
            let Ok(out) = ImageSurface::create(Format::ARgb32, rnd(w as f64 * p), rnd(h as f64 * p)) else { return };
            if let Ok(cr) = Context::new(&out) {
                let _ = cr.set_source_surface(&self.frame, -(rnd(x as f64 * p) as f64), -(rnd(y as f64 * p) as f64));
                let _ = cr.paint();
            }
            let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
            let path = std::env::temp_dir().join(format!("snip-{}-{nanos}.png", std::process::id()));
            if let Ok(mut f) = std::fs::File::create(&path) {
                let _ = out.write_to_png(&mut f);
            }
            let verb = if self.state["annotate"] == true { "shot" } else { "save" };
            self.result = Some(format!("{verb} {}", path.display()));
        } else {
            self.result = Some(format!("record {},{} {w}x{h}", x + self.mx, y + self.my));
        }
    }
}

fn toolbar(snip: &Shared, app: &Application, canvas: &DrawingArea) -> GBox {
    let bar = GBox::builder().halign(Align::Center).valign(Align::End).spacing(2).build();
    bar.add_css_class("snip-bar");

    // unchecked: screenshots go straight to the Screenshots folder
    let annotate = GBox::builder().spacing(8).valign(Align::Center).sensitive(snip.borrow().kind == "photo")
        .tooltip_text("Open screenshots in the annotation tool").build();

    let group = |items: &[(&'static str, &str, &str)], current: &str, set: Rc<dyn Fn(&'static str)>| {
        let mut first: Option<ToggleButton> = None;
        for &(value, icon, tip) in items {
            let b = ToggleButton::builder().icon_name(icon).tooltip_text(tip).build();
            match &first {
                Some(f) => b.set_group(Some(f)),
                None => first = Some(b.clone()),
            }
            b.set_active(value == current);
            let set = set.clone();
            b.connect_toggled(move |b| {
                if b.is_active() {
                    set(value);
                }
            });
            bar.append(&b);
        }
    };
    let sep = || gtk4::Separator::new(Orientation::Vertical);

    let (s, a) = (snip.clone(), annotate.clone());
    group(
        &[("photo", "camera-photo-symbolic", "Screenshot"), ("video", "camera-video-symbolic", "Record")],
        "photo",
        Rc::new(move |kind| {
            s.borrow_mut().kind = kind;
            a.set_sensitive(kind == "photo");
        }),
    );
    bar.append(&sep());
    let (s, c) = (snip.clone(), canvas.clone());
    group(
        &[
            ("area", "image-crop-symbolic", "Area"),
            ("window", "focus-windows-symbolic", "Window"),
            ("screen", "view-fullscreen-symbolic", "Full screen"),
        ],
        "area",
        Rc::new(move |mode| {
            {
                let mut s = s.borrow_mut();
                s.mode = mode;
                s.sel = None;
                s.hover = None;
            }
            c.queue_draw();
        }),
    );
    bar.append(&sep());

    annotate.add_css_class("snip-toggle");
    annotate.append(&gtk4::Label::new(Some("Edit")));
    let switch = gtk4::Switch::builder().active(snip.borrow().state["annotate"] == true).valign(Align::Center).build();
    let s = snip.clone();
    switch.connect_active_notify(move |sw| {
        let mut s = s.borrow_mut();
        s.state["annotate"] = json!(sw.is_active());
        save_state(&s.state);
    });
    annotate.append(&switch);
    bar.append(&annotate);

    bar.append(&sep());
    let close = Button::builder().icon_name("window-close-symbolic").tooltip_text("Cancel (Esc)").build();
    let a = app.clone();
    close.connect_clicked(move |_| a.quit());
    bar.append(&close);
    bar
}

fn main() -> glib::ExitCode {
    hypr_gtk4::preload_layer_shell();
    let Some(mon) = hypr_json("monitors").and_then(|m| m.as_array()?.iter().find(|m| m["focused"] == true).cloned()) else {
        eprintln!("no focused monitor");
        return glib::ExitCode::FAILURE;
    };
    let Some(snip) = Snip::new(&mon) else {
        eprintln!("could not capture the monitor (grim)");
        return glib::ExitCode::FAILURE;
    };
    let snip: Shared = Rc::new(RefCell::new(snip));
    let mon_name = mon["name"].as_str().unwrap_or("").to_string();

    let app = Application::builder().application_id("local.snip").build();
    let s = snip.clone();
    app.connect_activate(move |app| {
        let provider = gtk4::CssProvider::new();
        provider.load_from_string(CSS);
        gtk4::style_context_add_provider_for_display(
            &gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let win = ApplicationWindow::new(app);
        win.init_layer_shell();
        win.set_layer(Layer::Overlay);
        win.set_namespace(Some("snip"));
        win.set_keyboard_mode(KeyboardMode::Exclusive);
        win.set_exclusive_zone(-1);
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            win.set_anchor(edge, true);
        }
        let monitors = gdk::Display::default().unwrap().monitors();
        for i in 0..monitors.n_items() {
            let m = monitors.item(i).and_downcast::<gdk::Monitor>().unwrap();
            if m.connector().as_deref() == Some(mon_name.as_str()) {
                win.set_monitor(Some(&m));
            }
        }

        let canvas = DrawingArea::builder().hexpand(true).vexpand(true).build();
        let sd = s.clone();
        canvas.set_draw_func(move |_, cr, w, h| sd.borrow().draw(cr, w as f64, h as f64));
        canvas.set_cursor(gdk::Cursor::from_name("crosshair", None).as_ref());

        let drag = gtk4::GestureDrag::new();
        let (s1, c1) = (s.clone(), canvas.clone());
        drag.connect_drag_begin(move |_, x, y| {
            let mut s = s1.borrow_mut();
            s.drag_start = (x, y);
            if s.mode == "area" {
                s.sel = Some((x, y, 0.0, 0.0));
            }
            drop(s);
            c1.queue_draw();
        });
        let (s2, c2) = (s.clone(), canvas.clone());
        drag.connect_drag_update(move |_, dx, dy| {
            let mut s = s2.borrow_mut();
            if s.mode != "area" {
                return;
            }
            let (x0, y0) = s.drag_start;
            let (x1, y1) = (x0 + dx, y0 + dy);
            s.sel = Some((x0.min(x1), y0.min(y1), dx.abs(), dy.abs()));
            drop(s);
            c2.queue_draw();
        });
        let (s3, c3, a3) = (s.clone(), canvas.clone(), app.clone());
        drag.connect_drag_end(move |_, _dx, _dy| {
            let mut s = s3.borrow_mut();
            let (x0, y0) = s.drag_start;
            let done = match s.mode {
                "area" => match s.sel {
                    Some(sel) if sel.2 > 4.0 && sel.3 > 4.0 => {
                        s.finish(sel);
                        true
                    }
                    _ => {
                        s.sel = None;
                        false
                    }
                },
                "window" => match s.window_at(x0, y0) {
                    Some(t) => {
                        s.finish(t);
                        true
                    }
                    None => false,
                },
                _ => {
                    let full = (0.0, 0.0, s.lw as f64, s.lh as f64);
                    s.finish(full);
                    true
                }
            };
            drop(s);
            if done {
                a3.quit();
            } else {
                c3.queue_draw();
            }
        });
        canvas.add_controller(drag);

        let motion = gtk4::EventControllerMotion::new();
        let (s4, c4) = (s.clone(), canvas.clone());
        motion.connect_motion(move |_, x, y| {
            let mut s = s4.borrow_mut();
            if s.mode == "window" {
                let hover = s.window_at(x, y);
                if hover != s.hover {
                    s.hover = hover;
                    drop(s);
                    c4.queue_draw();
                }
            }
        });
        canvas.add_controller(motion);

        let keys = gtk4::EventControllerKey::new();
        let a = app.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                a.quit();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        win.add_controller(keys);

        let overlay = gtk4::Overlay::new();
        overlay.set_child(Some(&canvas));
        overlay.add_overlay(&toolbar(&s, app, &canvas));
        win.set_child(Some(&overlay));
        win.present();

        // quit cleanly when killed
        let mut signals = signal_hook::iterator::Signals::new([libc::SIGINT, libc::SIGTERM]).unwrap();
        std::thread::spawn(move || {
            for _ in signals.forever() {
                glib::idle_add_once(|| {
                    if let Some(a) = gtk4::gio::Application::default() {
                        a.quit();
                    }
                });
            }
        });
    });

    app.run_with_args::<&str>(&[]);
    if let Some(r) = snip.borrow().result.as_ref() {
        println!("{r}");
    }
    glib::ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snip(kind: &'static str, annotate: bool) -> Snip {
        // 2x HiDPI: a 400x200 px frame for a 200x100 logical monitor at (10, 20)
        let frame = ImageSurface::create(Format::ARgb32, 400, 200).unwrap();
        Snip {
            frame, px: 2.0, lw: 200, lh: 100, mx: 10, my: 20, windows: vec![(0.0, 0.0, 50.0, 50.0), (40.0, 40.0, 100.0, 50.0)],
            state: json!({"annotate": annotate}), kind, mode: "area", sel: None, hover: None, drag_start: (0.0, 0.0), result: None,
        }
    }

    #[test]
    fn photo_crops_in_physical_pixels_and_clamps() {
        let mut s = snip("photo", true);
        s.finish((150.0, 60.0, 100.0, 100.0)); // sticks out of the monitor: clamped to 50x40
        let r = s.result.unwrap();
        let path = r.strip_prefix("shot ").expect("annotate on -> shot");
        let img = ImageSurface::create_from_png(&mut std::fs::File::open(path).unwrap()).unwrap();
        assert_eq!((img.width(), img.height()), (100, 80));
        std::fs::remove_file(path).unwrap();
        let mut s = snip("photo", false);
        s.finish((0.0, 0.0, 10.0, 10.0));
        assert!(s.result.as_ref().unwrap().starts_with("save "));
        std::fs::remove_file(s.result.unwrap().strip_prefix("save ").unwrap()).unwrap();
    }

    #[test]
    fn video_reports_global_logical_region() {
        let mut s = snip("video", true);
        s.finish((5.0, 6.0, 30.0, 40.0));
        assert_eq!(s.result.as_deref(), Some("record 15,26 30x40")); // + monitor origin (10, 20)
    }

    #[test]
    fn window_hit_test_picks_topmost() {
        let s = snip("photo", true);
        assert_eq!(s.window_at(45.0, 45.0), Some((0.0, 0.0, 50.0, 50.0))); // first in the list wins
        assert_eq!(s.window_at(120.0, 60.0), Some((40.0, 40.0, 100.0, 50.0)));
        assert_eq!(s.window_at(199.0, 99.0), None);
    }
}
