use serde::Serialize;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Weather {
    pub temp: f64,
    pub code: u8,
    pub min: f64,
    pub max: f64,
    /// Next hours, starting with the current one.
    pub hourly: Vec<Hour>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Hour {
    pub time: String,
    pub temp: f64,
    pub code: u8,
}

/// Last known value plus whether the latest fetch failed.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Polled<T> {
    pub value: Option<T>,
    pub error: Option<String>,
}

impl<T> Default for Polled<T> {
    fn default() -> Self {
        Self { value: None, error: None }
    }
}

impl<T> Polled<T> {
    /// A success replaces the value; an error keeps the last value and records the message.
    pub fn update(&mut self, r: Result<T, String>) {
        match r {
            Ok(v) => {
                self.value = Some(v);
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }
}

pub const NO_NETWORK: &str = "нет сети";

pub fn parse_geocode(json: &str) -> Option<(f64, f64)> {
    let v: Value = serde_json::from_str(json).ok()?;
    let r = &v["results"][0];
    Some((r["latitude"].as_f64()?, r["longitude"].as_f64()?))
}

pub fn parse_forecast(json: &str) -> Option<Weather> {
    let v: Value = serde_json::from_str(json).ok()?;
    Some(Weather {
        temp: v["current"]["temperature_2m"].as_f64()?,
        code: v["current"]["weather_code"].as_u64()? as u8,
        min: v["daily"]["temperature_2m_min"][0].as_f64()?,
        max: v["daily"]["temperature_2m_max"][0].as_f64()?,
        hourly: parse_hourly(&v),
    })
}

/// Four hours starting with the current one (`current.time` is local, e.g. "2026-11-30T20:45").
fn parse_hourly(v: &Value) -> Vec<Hour> {
    let now = v["current"]["time"].as_str().unwrap_or("");
    let hour = format!("{}:00", now.get(..13).unwrap_or(""));
    let (Some(times), Some(temps), Some(codes)) = (
        v["hourly"]["time"].as_array(),
        v["hourly"]["temperature_2m"].as_array(),
        v["hourly"]["weather_code"].as_array(),
    ) else {
        return vec![];
    };
    let start = times.iter().position(|t| t.as_str() == Some(&hour)).unwrap_or(0);
    (start..times.len().min(start + 4))
        .filter_map(|i| {
            Some(Hour {
                time: times[i].as_str()?.get(11..16)?.to_string(),
                temp: temps.get(i)?.as_f64()?,
                code: codes.get(i)?.as_u64()? as u8,
            })
        })
        .collect()
}

fn get(url: &str) -> Result<String, String> {
    ureq::get(url)
        .timeout(std::time::Duration::from_secs(10))
        .call()
        .map_err(|_| NO_NETWORK.to_string())?
        .into_string()
        .map_err(|_| NO_NETWORK.to_string())
}

/// Coordinates of a city by name (any language Open-Meteo knows).
pub fn find_city(city: &str) -> Result<(f64, f64), String> {
    let geo = get(&format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1",
        urlencode(city.trim())
    ))?;
    parse_geocode(&geo).ok_or_else(|| format!("Город «{}» не найден", city.trim()))
}

pub fn fetch(city: &str) -> Result<Weather, String> {
    let (lat, lon) = find_city(city)?;
    let f = get(&format!(
        "https://api.open-meteo.com/v1/forecast?latitude={lat}&longitude={lon}&current=temperature_2m,weather_code&daily=temperature_2m_min,temperature_2m_max&hourly=temperature_2m,weather_code&timezone=auto&forecast_days=2"
    ))?;
    parse_forecast(&f).ok_or_else(|| "погода: неожиданный ответ".to_string())
}

fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORECAST: &str = r#"{"latitude":55.75,"longitude":37.62,"current":{"time":"2026-11-30T20:45","temperature_2m":-3.4,"weather_code":71},"daily":{"time":["2026-11-30"],"temperature_2m_min":[-6.1],"temperature_2m_max":[-1.2]},"hourly":{"time":["2026-11-30T19:00","2026-11-30T20:00","2026-11-30T21:00","2026-11-30T22:00","2026-11-30T23:00","2026-12-01T00:00"],"temperature_2m":[-3.0,-3.3,-3.9,-4.4,-5.0,-5.2],"weather_code":[3,71,71,3,3,0]}}"#;

    fn h(time: &str, temp: f64, code: u8) -> Hour {
        Hour { time: time.into(), temp, code }
    }

    #[test]
    fn parse_forecast_ok() {
        assert_eq!(
            parse_forecast(FORECAST),
            Some(Weather {
                temp: -3.4,
                code: 71,
                min: -6.1,
                max: -1.2,
                hourly: vec![h("20:00", -3.3, 71), h("21:00", -3.9, 71), h("22:00", -4.4, 3), h("23:00", -5.0, 3)],
            })
        );
    }

    #[test]
    fn parse_geocode_ok() {
        let j = r#"{"results":[{"name":"Moscow","latitude":55.75222,"longitude":37.61556}]}"#;
        assert_eq!(parse_geocode(j), Some((55.75222, 37.61556)));
    }

    #[test]
    fn parse_geocode_empty_results_is_none() {
        assert_eq!(parse_geocode(r#"{"generationtime_ms":0.5}"#), None);
        assert_eq!(parse_geocode(r#"{"results":[]}"#), None);
    }

    #[test]
    fn weather_error_keeps_last_value() {
        let w = Weather { temp: 1.0, code: 0, min: 0.0, max: 2.0, hourly: vec![] };
        let mut p = Polled::default();
        p.update(Ok(w.clone()));
        assert_eq!(p.error, None);
        p.update(Err("нет сети".into()));
        assert_eq!(p.value, Some(w.clone()));
        assert_eq!(p.error.as_deref(), Some("нет сети"));
        p.update(Ok(w));
        assert_eq!(p.error, None);
    }
}
