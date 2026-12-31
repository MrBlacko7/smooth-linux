//! Weather and geocoding from Open-Meteo — the same service and the same answers the Windows build asks
//! (see `crates/shell/src/jobs.rs` in the repository), so a town saved in a Smooth config means the same
//! thing here.

use smooth_core::config::Units;
use smooth_core::feeds::Town;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct Now {
    pub temp: f32,
    pub feels: f32,
    pub code: u16,
    pub is_day: bool,
    pub wind: f32,
}

#[derive(Clone, Debug)]
pub struct Day {
    pub date: String,
    pub code: u16,
    pub tmax: f32,
    pub tmin: f32,
}

#[derive(Clone, Debug, Default)]
pub struct Weather {
    pub now: Option<Now>,
    pub days: Vec<Day>,
    pub town_name: String,
    pub fetched: Option<Instant>,
    pub error: Option<String>,
}

pub type SharedWeather = Arc<Mutex<Weather>>;

pub fn new_shared() -> SharedWeather {
    Arc::new(Mutex::new(Weather::default()))
}

fn urlencode(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            b' ' => out.push_str("%20"),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn temp_unit(units: Units) -> &'static str {
    match units {
        Units::Celsius => "celsius",
        Units::Fahrenheit => "fahrenheit",
    }
}

/// One request for now and the week, as the Windows build does it in two.
fn fetch(town: &Town, units: Units) -> Result<(Now, Vec<Day>), String> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}\
         &current=temperature_2m,apparent_temperature,weather_code,is_day,wind_speed_10m\
         &daily=weather_code,temperature_2m_max,temperature_2m_min\
         &timezone=auto&forecast_days=7&temperature_unit={u}",
        lat = town.lat,
        lon = town.lon,
        u = temp_unit(units)
    );
    let body: serde_json::Value = ureq::get(&url)
        .call()
        .map_err(|e| e.to_string())?
        .into_string()
        .map_err(|e| e.to_string())?
        .parse()
        .map_err(|e: serde_json::Error| e.to_string())?;

    let cur = &body["current"];
    let now = Now {
        temp: cur["temperature_2m"].as_f64().unwrap_or(0.0) as f32,
        feels: cur["apparent_temperature"].as_f64().unwrap_or(0.0) as f32,
        code: cur["weather_code"].as_u64().unwrap_or(0) as u16,
        is_day: cur["is_day"].as_u64().unwrap_or(1) != 0,
        wind: cur["wind_speed_10m"].as_f64().unwrap_or(0.0) as f32,
    };
    let mut days = Vec::new();
    if let (Some(codes), Some(maxs), Some(mins), Some(dates)) = (
        body["daily"]["weather_code"].as_array(),
        body["daily"]["temperature_2m_max"].as_array(),
        body["daily"]["temperature_2m_min"].as_array(),
        body["daily"]["time"].as_array(),
    ) {
        for i in 0..codes.len().min(maxs.len()).min(mins.len()).min(dates.len()) {
            days.push(Day {
                date: dates[i].as_str().unwrap_or("").to_string(),
                code: codes[i].as_u64().unwrap_or(0) as u16,
                tmax: maxs[i].as_f64().unwrap_or(0.0) as f32,
                tmin: mins[i].as_f64().unwrap_or(0.0) as f32,
            });
        }
    }
    Ok((now, days))
}

/// Start the fetch on a background thread; the result lands in `shared` for the bar to pick up.
pub fn refresh(shared: &SharedWeather, town: &Town, units: Units) {
    let shared = shared.clone();
    let town = town.clone();
    std::thread::spawn(move || {
        let mut w = shared.lock().unwrap();
        w.error = None;
        match fetch(&town, units) {
            Ok((now, days)) => {
                w.now = Some(now);
                w.days = days;
                w.town_name = town.name.clone();
                w.fetched = Some(Instant::now());
            }
            Err(e) => {
                w.error = Some(e);
            }
        }
    });
}

pub fn stale(w: &Weather, max_age: Duration) -> bool {
    match w.fetched {
        None => true,
        Some(t) => t.elapsed() >= max_age,
    }
}

/// Find a town by name, the way the Windows settings box does: the Open-Meteo geocoder, first match.
pub fn geocode(name: &str) -> Option<Town> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?count=50&language=en&name={}",
        urlencode(name.trim())
    );
    let body: serde_json::Value = ureq::get(&url).call().ok()?.into_string().ok()?.parse().ok()?;
    let results = body["results"].as_array()?;
    if results.is_empty() {
        return None;
    }
    // Prefer an exact name match over whatever the geocoder ordered first.
    let want = name.trim().to_lowercase();
    let pick = results
        .iter()
        .find(|r| r["name"].as_str().map(|n| n.to_lowercase()) == Some(want.clone()))
        .or(results.first())?;
    Some(Town {
        name: pick["name"].as_str()?.to_string(),
        region: pick["admin1"].as_str().unwrap_or("").to_string(),
        lat: pick["latitude"].as_f64()?,
        lon: pick["longitude"].as_f64()?,
    })
}

/// WMO weather codes to words and a symbol, the way the bar shows them.
pub fn code_desc(code: u16, is_day: bool) -> (&'static str, &'static str) {
    match code {
        0 => ("Clear", if is_day { "☀️" } else { "🌙" }),
        1 => ("Mostly clear", if is_day { "🌤️" } else { "🌙" }),
        2 => ("Partly cloudy", if is_day { "⛅" } else { "☁️" }),
        3 => ("Overcast", "☁️"),
        45 | 48 => ("Fog", "🌫️"),
        51 | 53 | 55 => ("Drizzle", "🌦️"),
        56 | 57 => ("Freezing drizzle", "🌧️"),
        61 => ("Rain", "🌧️"),
        63 => ("Rain", "🌧️"),
        65 => ("Heavy rain", "🌧️"),
        66 | 67 => ("Freezing rain", "🌧️"),
        71 => ("Snow", "🌨️"),
        73 => ("Snow", "🌨️"),
        75 => ("Heavy snow", "❄️"),
        77 => ("Snow grains", "❄️"),
        80 | 81 => ("Rain showers", "🌦️"),
        82 => ("Violent showers", "🌧️"),
        85 | 86 => ("Snow showers", "🌨️"),
        95 => ("Thunderstorm", "⛈️"),
        96 | 99 => ("Thunderstorm, hail", "⛈️"),
        _ => ("", "🌡️"),
    }
}