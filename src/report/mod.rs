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
use crate::models::{DailyForecastResponse, Measurement};
use crate::output::strip_nulls;
use crate::params::Days;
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

/// Renders one city's forecast exactly as the original program printed it.
pub fn render_city(w: &DailyForecastResponse) -> Result<String> {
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
    let _ = writeln!(
        out,
        "Más información: {}",
        day.link.as_deref().unwrap_or("")
    );
    let _ = writeln!(out, "{SEPARATOR}");
    Ok(out)
}

pub struct ReportOptions {
    /// Root of the legacy per-day cache (`share/`). `None` disables it.
    pub legacy_cache_root: Option<PathBuf>,
    pub date: DateTime<Utc>,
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
            match fetch_city(client, &city.code, opts)
                .await
                .and_then(|w| render_city(&w))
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
