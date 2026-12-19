#!/usr/bin/env python3
# ================================================================
#  Waybar weather module (custom/weather): current location, via Open-Meteo
#
#  weather.py          icon + temperature, tooltip with details
#  weather.py spacer   a blank while there is weather to show (keeps the
#                      clock centred, see custom/weather-spacer)
#  The last good answer is cached, so a failed request keeps showing it.
# ================================================================

import json
import os
import sys
import time
import urllib.request

# The location comes from the public IP (approximate, city level) and is
# re-checked every LOCATION_AGE seconds, so it follows the laptop around.
GEO_URL = "https://ipwho.is/"
URL = ("https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}"
       "&current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m"
       "&timezone=auto")
CACHE = os.path.expanduser("~/.cache/weather.json")
LOCATION_AGE = 3600
MAX_AGE = 6 * 3600  # older data is not shown

# WMO weather code -> (day icon, night icon, description)
CODES = {
    0: ("󰖙", "󰖔", "Clear"),
    1: ("󰖙", "󰖔", "Mostly clear"),
    2: ("󰖕", "󰼱", "Partly cloudy"),
    3: ("󰖐", "󰖐", "Overcast"),
    45: ("󰖑", "󰖑", "Fog"),
    48: ("󰖑", "󰖑", "Rime fog"),
    51: ("󰖗", "󰖗", "Light drizzle"),
    53: ("󰖗", "󰖗", "Drizzle"),
    55: ("󰖗", "󰖗", "Heavy drizzle"),
    56: ("󰖗", "󰖗", "Freezing drizzle"),
    57: ("󰖗", "󰖗", "Freezing drizzle"),
    61: ("󰖗", "󰖗", "Light rain"),
    63: ("󰖗", "󰖗", "Rain"),
    65: ("󰖖", "󰖖", "Heavy rain"),
    66: ("󰙿", "󰙿", "Freezing rain"),
    67: ("󰙿", "󰙿", "Freezing rain"),
    71: ("󰖘", "󰖘", "Light snow"),
    73: ("󰖘", "󰖘", "Snow"),
    75: ("󰼶", "󰼶", "Heavy snow"),
    77: ("󰖘", "󰖘", "Snow grains"),
    80: ("󰖗", "󰖗", "Light showers"),
    81: ("󰖖", "󰖖", "Showers"),
    82: ("󰖖", "󰖖", "Heavy showers"),
    85: ("󰖘", "󰖘", "Snow showers"),
    86: ("󰼶", "󰼶", "Heavy snow showers"),
    95: ("󰖓", "󰖓", "Thunderstorm"),
    96: ("󰙾", "󰙾", "Thunderstorm with hail"),
    99: ("󰙾", "󰙾", "Thunderstorm with hail"),
}


def load():
    """Cached weather as (data, fetched_at), refreshed from the API when stale."""
    cached = None
    try:
        cached = json.load(open(CACHE))
    except (OSError, ValueError):
        pass
    if cached and time.time() - cached["at"] < 300:
        return cached
    try:
        place = cached.get("place") if cached else None
        if not place or time.time() - place["at"] > LOCATION_AGE:
            with urllib.request.urlopen(GEO_URL, timeout=5) as r:
                geo = json.load(r)
            if not geo.get("success", True):
                raise ValueError("geolocation failed")
            place = {"at": time.time(), "city": geo["city"],
                     "lat": geo["latitude"], "lon": geo["longitude"]}
        with urllib.request.urlopen(URL.format(place["lat"], place["lon"]), timeout=5) as r:
            data = json.load(r)["current"]
        cached = {"at": time.time(), "current": data, "place": place}
        os.makedirs(os.path.dirname(CACHE), exist_ok=True)
        json.dump(cached, open(CACHE, "w"))
    except (OSError, ValueError, KeyError):
        pass
    if cached and time.time() - cached["at"] < MAX_AGE:
        return cached
    return None


def main():
    got = load()
    if "spacer" in sys.argv:
        print(json.dumps({"text": " " if got else ""}))
        return
    if not got:
        print(json.dumps({"text": ""}))
        return
    cur = got["current"]
    day, night, desc = CODES.get(cur["weather_code"], ("󰖐", "󰖐", "Unknown"))
    icon = day if cur.get("is_day", 1) else night
    temp = round(cur["temperature_2m"])
    feels = round(cur["apparent_temperature"])
    print(json.dumps({
        "text": f"{icon} {temp}°",
        "tooltip": f"{got['place']['city']}: {desc}, {temp}°C\nFeels like {feels}°C, wind {round(cur['wind_speed_10m'])} km/h",
    }))


if __name__ == "__main__":
    main()
