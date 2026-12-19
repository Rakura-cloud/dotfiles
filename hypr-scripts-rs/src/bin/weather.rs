//! Waybar weather module (port of weather.py): current location via Open-Meteo
use hypr_scripts::{codes::CODES, home};
use serde_json::{json, Value};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const GEO_URL: &str = "https://ipwho.is/";
const LOCATION_AGE: f64 = 3600.0;
const MAX_AGE: f64 = 6.0 * 3600.0; // older data is not shown

fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

fn get_json(agent: &ureq::Agent, url: &str) -> Option<Value> {
    agent.get(url).call().ok()?.body_mut().read_json().ok()
}

fn fetch(cached: &Option<Value>) -> Option<Value> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(5))).build().into();
    let place = cached
        .as_ref()
        .map(|c| c["place"].clone())
        .filter(|p| p["at"].as_f64().is_some_and(|at| now() - at <= LOCATION_AGE));
    let place = match place {
        Some(p) => p,
        None => {
            let geo = get_json(&agent, GEO_URL)?;
            if geo["success"] == false {
                return None;
            }
            json!({"at": now(), "city": geo["city"], "lat": geo["latitude"], "lon": geo["longitude"]})
        }
    };
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}\
         &current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m&timezone=auto",
        place["lat"], place["lon"]
    );
    let current = get_json(&agent, &url)?["current"].clone();
    Some(json!({"at": now(), "current": current, "place": place}))
}

/// Cached weather, refreshed from the API when stale.
fn load() -> Option<Value> {
    let path = home().join(".cache/weather.json");
    let mut cached: Option<Value> =
        std::fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str(&s).ok()).filter(|c: &Value| c["at"].is_f64());
    if cached.as_ref().is_some_and(|c| now() - c["at"].as_f64().unwrap() < 300.0) {
        return cached;
    }
    if let Some(fresh) = fetch(&cached) {
        let _ = std::fs::create_dir_all(path.parent().unwrap());
        let _ = std::fs::write(&path, fresh.to_string());
        cached = Some(fresh);
    }
    cached.filter(|c| now() - c["at"].as_f64().unwrap() < MAX_AGE)
}

fn main() {
    let got = load();
    if std::env::args().any(|a| a == "spacer") {
        println!("{}", json!({"text": if got.is_some() { " " } else { "" }}));
        return;
    }
    let Some(got) = got else {
        println!("{}", json!({"text": ""}));
        return;
    };
    let cur = &got["current"];
    let code = cur["weather_code"].as_i64().unwrap_or(-1);
    let (day, night, desc) = CODES.iter().find(|c| c.0 == code).map_or(("\u{f0590}", "\u{f0590}", "Unknown"), |c| (c.1, c.2, c.3));
    let icon = if cur["is_day"].as_i64().unwrap_or(1) != 0 { day } else { night };
    let round = |k: &str| cur[k].as_f64().unwrap_or(0.0).round_ties_even() as i64; // Python rounds half to even
    let (temp, feels, wind) = (round("temperature_2m"), round("apparent_temperature"), round("wind_speed_10m"));
    println!(
        "{}",
        json!({
            "text": format!("{icon} {temp}°"),
            "tooltip": format!("{}: {desc}, {temp}°C\nFeels like {feels}°C, wind {wind} km/h", got["place"]["city"].as_str().unwrap_or("")),
        })
    );
}
