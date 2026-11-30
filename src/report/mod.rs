//! The daily Slack-style weather report (the program's original behaviour).

pub mod icons;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::client::AccuWeatherClient;
use crate::error::{Error, Result};
use crate::models::{CurrentConditions, DailyAlarm, DailyForecastResponse, Measurement};
use crate::output::strip_nulls;
use crate::params::{AlarmDays, Days};
use icons::convert_icon;

pub const SEPARATOR: &str = "***************************";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct City {
    pub name: String,
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Country {
    pub name: String,
    pub flag: String,
    pub cities: Vec<City>,
}

/// Reads the countries/cities JSON file.
pub fn load_cities(path: &Path) -> Result<Vec<Country>> {
    if !path.is_file() {
        return Err(Error::InvalidInput(format!(
            "not a file: {}",
            path.display()
        )));
    }
    let raw = fs::read_to_string(path)?;
    serde_json::from_str(&raw).map_err(|e| {
        Error::InvalidInput(format!(
            "{} is not a valid cities file: {e}",
            path.display()
        ))
    })
}

/// `<root>/YYYY/MM/DD/<code>.json`, the cache layout used since the first version.
pub fn legacy_cache_path(root: &Path, date: DateTime<Utc>, code: &str) -> PathBuf {
    root.join(date.format("%Y").to_string())
        .join(date.format("%m").to_string())
        .join(date.format("%d").to_string())
        .join(format!("{code}.json"))
}

fn value(m: &Measurement) -> String {
    m.value.map_or_else(|| "?".to_owned(), |v| v.to_string())
}

fn with_unit(m: &Measurement) -> String {
    match &m.unit {
        Some(unit) => format!("{} {unit}", value(m)),
        None => value(m),
    }
}

/// Renders one city's forecast exactly as the original program printed it.
pub fn render_city(w: &DailyForecastResponse) -> Result<String> {
    render_city_with(w, &[])
}

/// Renders one city's forecast with extra lines (current conditions, alarms) placed before the
/// "Más información" line. With no extra lines the output equals [`render_city`].
pub fn render_city_with(w: &DailyForecastResponse, extra_lines: &[String]) -> Result<String> {
    let day = w
        .daily_forecasts
        .first()
        .ok_or_else(|| Error::InvalidInput("forecast response has no days".to_owned()))?;
    let mut out = String::new();
    // Writing to a String cannot fail.
    let _ = writeln!(out, "{}", w.headline.text);
    let _ = writeln!(
        out,
        "Máxima: {} C| Mínima: {} C",
        value(&day.temperature.maximum),
        value(&day.temperature.minimum)
    );
    let _ = writeln!(
        out,
        "Día {} ({}) | Noche {} ({})",
        convert_icon(day.day.icon),
        day.day.icon_phrase,
        convert_icon(day.night.icon),
        day.night.icon_phrase,
    );
    for line in extra_lines {
        let _ = writeln!(out, "{line}");
    }
    let _ = writeln!(
        out,
        "Más información: {}",
        day.link.as_deref().unwrap_or("")
    );
    let _ = writeln!(out, "{SEPARATOR}");
    Ok(out)
}

/// `Ahora: 23.1 C, Mayormente soleado` from current conditions (metric).
pub fn render_current(c: &CurrentConditions) -> String {
    let temp = c
        .temperature
        .as_ref()
        .map_or_else(|| "?".to_owned(), |t| with_unit(&t.metric));
    let icon = c.weather_icon.map(convert_icon).unwrap_or("");
    let text = c.weather_text.as_deref().unwrap_or("");
    let icon = if icon.is_empty() {
        String::new()
    } else {
        format!(" {icon}")
    };
    format!("Ahora: {temp}{icon}, {text}")
}

/// `Alarmas: Rain 12.7 mm, WindGust 70 km/h` for today's alarms (metric), or
/// `Alarmas: ninguna`.
pub fn render_alarms(days: &[DailyAlarm]) -> String {
    let parts: Vec<String> = days
        .first()
        .map(|d| d.alarms.as_slice())
        .unwrap_or_default()
        .iter()
        .map(|a| match &a.value {
            Some(v) => format!("{} {}", a.alarm_type, with_unit(&v.metric)),
            None => a.alarm_type.clone(),
        })
        .collect();
    if parts.is_empty() {
        "Alarmas: ninguna".to_owned()
    } else {
        format!("Alarmas: {}", parts.join(", "))
    }
}

pub struct ReportOptions {
    /// Root of the legacy per-day cache (`share/`). `None` disables it.
    pub legacy_cache_root: Option<PathBuf>,
    pub date: DateTime<Utc>,
    /// Add a line with the current temperature and conditions.
    pub with_current: bool,
    /// Add a line with today's weather alarms.
    pub with_alarms: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ReportSummary {
    pub cities: usize,
    pub failed: usize,
}

/// Gets one city's forecast: from the legacy cache file when present and readable, otherwise
/// from the API (and then saved to the legacy cache).
pub async fn fetch_city(
    client: &AccuWeatherClient,
    code: &str,
    opts: &ReportOptions,
) -> Result<DailyForecastResponse> {
    let path = opts
        .legacy_cache_root
        .as_ref()
        .map(|root| legacy_cache_path(root, opts.date, code));

    if let Some(path) = &path {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok(w) = serde_json::from_str(&raw) {
                return Ok(w);
            }
        }
    }

    let w = client.forecasts().daily(code, Days::One, false).await?;

    if let Some(path) = &path {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let value = serde_json::to_value(&w).map_err(std::io::Error::other)?;
        let pretty =
            serde_json::to_string_pretty(&strip_nulls(value)).map_err(std::io::Error::other)?;
        fs::write(path, pretty)?;
    }
    Ok(w)
}

/// The optional lines for one city. A failure here does not fail the city: the line says the
/// data is unavailable and why.
async fn extra_lines(client: &AccuWeatherClient, code: &str, opts: &ReportOptions) -> Vec<String> {
    let mut lines = Vec::new();
    if opts.with_current {
        lines.push(match client.current().get(code, false, false).await {
            Ok(c) => render_current(&c),
            Err(e) => format!("Ahora: no disponible ({e})"),
        });
    }
    if opts.with_alarms {
        lines.push(match client.alarms().daily(code, AlarmDays::One).await {
            Ok(days) => render_alarms(&days),
            Err(e) => format!("Alarmas: no disponible ({e})"),
        });
    }
    lines
}

/// Runs the report for every city. A failing city prints its error and the report continues.
pub async fn run(
    client: &AccuWeatherClient,
    countries: &[Country],
    opts: &ReportOptions,
    out: &mut impl Write,
) -> Result<ReportSummary> {
    let mut summary = ReportSummary::default();
    for country in countries {
        writeln!(out, "{} {}", country.name, country.flag)?;
        for city in &country.cities {
            summary.cities += 1;
            writeln!(out, "{}", city.name)?;
            let extra = extra_lines(client, &city.code, opts).await;
            match fetch_city(client, &city.code, opts)
                .await
                .and_then(|w| render_city_with(&w, &extra))
            {
                Ok(text) => write!(out, "{text}")?,
                Err(e) => {
                    summary.failed += 1;
                    writeln!(out, "No se pudo obtener el pronóstico: {e}")?;
                    writeln!(out, "{SEPARATOR}")?;
                }
            }
        }
        writeln!(out)?;
    }
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn check_path() {
        let date = Utc.with_ymd_and_hms(2026, 3, 7, 12, 0, 0).unwrap();
        let path = legacy_cache_path(Path::new("share"), date, "349269");
        assert_eq!(path, PathBuf::from("share/2026/03/07/349269.json"));
    }

    #[test]
    fn throw_error_if_file_path_is_incorrect() {
        assert!(load_cities(Path::new("/what/is/this/route")).is_err());
    }

    #[test]
    fn example_cities_file_is_valid() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("cities.example.json");
        let countries = load_cities(&path).unwrap();
        assert!(!countries.is_empty());
        assert!(countries.iter().all(|c| !c.cities.is_empty()));
    }

    #[test]
    fn invalid_cities_file_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.json");
        fs::write(&path, "[{ nope").unwrap();
        let err = load_cities(&path).unwrap_err().to_string();
        assert!(err.contains("not a valid cities file"), "{err}");
    }

    #[test]
    fn legacy_cache_file_from_old_version_parses() {
        // Shape written by version 0.1.0 (serde of its minimal structs).
        let old = r#"{
          "Headline": { "Text": "Lluvias por la tarde" },
          "DailyForecasts": [{
            "Date": "2026-11-30T07:00:00-03:00",
            "Day": { "Icon": 12, "IconPhrase": "Lluvias" },
            "Night": { "Icon": 34, "IconPhrase": "Mayormente despejado" },
            "Temperature": {
              "Minimum": { "Value": 15.2, "Unit": "C", "UnitType": 17 },
              "Maximum": { "Value": 24.0, "Unit": "C", "UnitType": 17 }
            },
            "Link": "http://www.accuweather.com/x"
          }]
        }"#;
        let w: DailyForecastResponse = serde_json::from_str(old).unwrap();
        assert_eq!(
            render_city(&w).unwrap(),
            "Lluvias por la tarde\n\
             Máxima: 24 C| Mínima: 15.2 C\n\
             Día :nube_de_lluvia: (Lluvias) | Noche :luna_llena_con_cara: (Mayormente despejado)\n\
             Más información: http://www.accuweather.com/x\n\
             ***************************\n"
        );
    }
}
