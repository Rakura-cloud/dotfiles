//! Power menu (port of power-menu.py): dims the focused monitor and shows
//! [sleep | lock | restart | shut down]. Arrows/Tab move, Enter picks, Esc or a click outside cancels.
use gtk4::prelude::*;
use gtk4::{gdk, glib, Align, Application, ApplicationWindow, Box as GBox, Button, Image, Label, Orientation};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::os::unix::process::CommandExt;
use std::process::Command;
use std::rc::Rc;

// (label, icon, command, css class); the first one has focus, so Enter sleeps
const ACTIONS: [(&str, &str, &str, Option<&str>); 4] = [
    ("Sleep", "system-suspend-symbolic", "systemctl suspend", None),
    ("Lock", "system-lock-screen-symbolic", "loginctl lock-session", None),
    ("Restart", "system-reboot-symbolic", "systemctl reboot", None),
    ("Shut down", "system-shutdown-symbolic", "systemctl poweroff", Some("danger")),
];

// same look as snip's toolbar
const CSS: &str = r#"
window.power-menu { background: alpha(black, 0.45); }
.power-bar {
    background: alpha(#1e1e1e, 0.95); color: white; border-radius: 12px; padding: 6px;
    box-shadow: 0 4px 16px alpha(black, 0.5);
}
.power-bar button {
    min-width: 76px; min-height: 64px; padding: 0; border-radius: 8px;
    background: none; color: white; box-shadow: none; border: none; outline: none;
}
.power-bar button:hover         { background: alpha(white, 0.12); }
.power-bar button:focus-visible { background: alpha(white, 0.24); }
.power-bar button.danger               { color: #ff5f57; }
.power-bar button.danger:hover         { background: alpha(#ff5f57, 0.16); }
.power-bar button.danger:focus-visible { background: alpha(#ff5f57, 0.28); }
.power-bar button label { font-size: 0.85em; }
"#;

fn focused_monitor() -> Option<String> {
    let mons = hypr_scripts::hypr_json("monitors")?;
    mons.as_array()?.iter().find(|m| m["focused"] == true)?["name"].as_str().map(String::from)
}

fn main() -> glib::ExitCode {
    hypr_gtk4::preload_layer_shell();
    let app = Application::builder().application_id("local.power-menu").build();
    let command: Rc<RefCell<Option<&'static str>>> = Rc::default();
    let win: Rc<RefCell<Option<ApplicationWindow>>> = Rc::default();

    let (cmd, w) = (command.clone(), win.clone());
    app.connect_activate(move |app| {
        // launched again while open (power button pressed again)
        if let Some(win) = w.borrow().as_ref() {
            win.present();
            return;
        }
        // above USER: ~/.config/gtk-4.0/gtk.css imports the whole theme, whose opaque
        // window background would hide the dimmed screen
        let provider = gtk4::CssProvider::new();
        provider.load_from_string(CSS);
        gtk4::style_context_add_provider_for_display(
            &gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_USER + 1);

        let window = ApplicationWindow::new(app);
        window.add_css_class("power-menu");
        window.init_layer_shell();
        window.set_layer(Layer::Overlay);
        window.set_namespace(Some("power-menu"));
        window.set_keyboard_mode(KeyboardMode::Exclusive);
        window.set_exclusive_zone(-1);
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            window.set_anchor(edge, true);
        }
        if let Some(name) = focused_monitor() {
            let monitors = gdk::Display::default().unwrap().monitors();
            for i in 0..monitors.n_items() {
                let m = monitors.item(i).and_downcast::<gdk::Monitor>().unwrap();
                if m.connector().as_deref() == Some(name.as_str()) {
                    window.set_monitor(Some(&m));
                }
            }
        }

        let bar = GBox::builder().halign(Align::Center).valign(Align::Center).spacing(2).build();
        bar.add_css_class("power-bar");
        let mut first: Option<Button> = None;
        for (label, icon, command, css) in ACTIONS {
            let content = GBox::builder().orientation(Orientation::Vertical).spacing(6).valign(Align::Center).build();
            content.append(&Image::builder().icon_name(icon).pixel_size(22).build());
            content.append(&Label::new(Some(label)));
            let b = Button::builder().child(&content).build();
            if let Some(c) = css {
                b.add_css_class(c);
            }
            let (app, cmd) = (app.clone(), cmd.clone());
            b.connect_clicked(move |_| {
                *cmd.borrow_mut() = Some(command);
                app.quit();
            });
            bar.append(&b);
            first.get_or_insert(b);
        }
        window.set_child(Some(&bar));

        let keys = gtk4::EventControllerKey::new();
        let a = app.clone();
        keys.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                a.quit();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
        window.add_controller(keys);

        // a click on the dimmed background cancels
        let click = gtk4::GestureClick::new();
        let (a, win2, bar2) = (app.clone(), window.clone(), bar.clone());
        click.connect_released(move |_, _, x, y| {
            let hit = win2.pick(x, y, gtk4::PickFlags::DEFAULT);
            if !hit.is_some_and(|h| h == bar2 || h.is_ancestor(&bar2)) {
                a.quit();
            }
        });
        window.add_controller(click);

        window.present();
        if let Some(b) = first {
            b.grab_focus();
        }
        // signal-hook thread -> main loop: quit cleanly on SIGINT/SIGTERM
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
        *w.borrow_mut() = Some(window);
    });

    let code = app.run_with_args::<&str>(&[]);
    // run after the overlay is gone, so it never shows up on the lock screen
    if let Some(c) = command.borrow().as_ref() {
        let mut cmd = Command::new("sh");
        cmd.arg("-c").arg(c);
        unsafe { cmd.pre_exec(|| { libc::setsid(); Ok(()) }) };
        let _ = cmd.spawn();
    }
    code
}
