//! Waybar media modules (port of media-status.py): cover | spacer | bell-spacer | toggle
use hypr_scripts::media::{cover_path, pick_player, playerctl};
use hypr_scripts::run_timeout;
use serde_json::json;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |a: &str| args.iter().any(|x| x == a);

    if has("bell-spacer") {
        // a blank while the notification bell is shown (Do not disturb is on)
        let dnd = run_timeout("hokum", &["dnd", "--json"], 2).is_some_and(|o| o.contains(r#""dnd":true"#));
        println!("{}", json!({"text": if dnd { " " } else { "" }}));
        return;
    }
    let Some((name, status)) = pick_player() else {
        if has("cover") {
            // waybar's image module keeps the old picture on empty output, but
            // hides itself when the path does not exist
            println!("/nonexistent");
        } else {
            println!("{}", json!({"text": "", "class": "none"}));
        }
        return;
    };
    if has("toggle") {
        playerctl(&["-p", &name, if status == "Playing" { "pause" } else { "play" }]);
    } else if has("spacer") {
        println!("{}", json!({"text": " ", "class": "spacer"}));
    } else if has("cover") {
        println!("{}", cover_path(&playerctl(&["-p", &name, "metadata", "mpris:artUrl"])).unwrap_or_default());
    }
}
