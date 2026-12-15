//! Free, zero-API-key Open-Meteo 7-day weather forecast adapter (strictly opt-in).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DailyWeather {
    pub date: String,
    pub temp_max_c: f32,
    pub temp_min_c: f32,
    pub weather_code: i32,
    pub icon: String,
}

pub fn wmo_code_to_icon(code: i32) -> &'static str {
    match code {
        0 => "☀️",
        1..=3 => "⛅",
        45 | 48 => "🌫",
        51..=67 | 80..=82 => "🌧",
        71..=77 | 85 | 86 => "❄️",
        95..=99 => "⛈",
        _ => "☁️",
    }
}

pub async fn fetch_open_meteo_7day(lat: f64, lon: f64) -> Result<Vec<DailyWeather>, String> {
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat:.4}&longitude={lon:.4}&daily=weather_code,temperature_2m_max,temperature_2m_min&timezone=auto&forecast_days=7"
    );
    let body: serde_json::Value = reqwest::get(&url)
        .await
        .map_err(|e| e.to_string())?
        .json()
        .await
        .map_err(|e| e.to_string())?;
    let dates = body["daily"]["time"].as_array().ok_or("missing dates")?;
    let maxs = body["daily"]["temperature_2m_max"]
        .as_array()
        .ok_or("missing maxs")?;
    let mins = body["daily"]["temperature_2m_min"]
        .as_array()
        .ok_or("missing mins")?;
    let codes = body["daily"]["weather_code"]
        .as_array()
        .ok_or("missing codes")?;

    let mut out = Vec::with_capacity(dates.len());
    for (i, date_val) in dates.iter().enumerate() {
        let code = codes.get(i).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
        out.push(DailyWeather {
            date: date_val.as_str().unwrap_or_default().to_string(),
            temp_max_c: maxs.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
            temp_min_c: mins.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
            weather_code: code,
            icon: wmo_code_to_icon(code).to_string(),
        });
    }
    Ok(out)
}
