use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Weather {
    pub temp: f64,
    pub code: u8,
    pub min: f64,
    pub max: f64,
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
    pub fn update(&mut self, _r: Result<T, String>) {
        unimplemented!()
    }
}

pub fn parse_geocode(_json: &str) -> Option<(f64, f64)> {
    unimplemented!()
}

pub fn parse_forecast(_json: &str) -> Option<Weather> {
    unimplemented!()
}

pub fn fetch(_city: &str) -> Result<Weather, String> {
    unimplemented!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FORECAST: &str = r#"{"latitude":55.75,"longitude":37.62,"current":{"time":"2026-11-30T20:00","temperature_2m":-3.4,"weather_code":71},"daily":{"time":["2026-11-30"],"temperature_2m_min":[-6.1],"temperature_2m_max":[-1.2]}}"#;

    #[test]
    fn parse_forecast_ok() {
        assert_eq!(
            parse_forecast(FORECAST),
            Some(Weather { temp: -3.4, code: 71, min: -6.1, max: -1.2 })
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
        let w = Weather { temp: 1.0, code: 0, min: 0.0, max: 2.0 };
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
