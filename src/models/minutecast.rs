//! MinuteCast models.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Minute-by-minute precipitation forecast for the next 120 minutes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MinuteForecast {
    pub summary: MinuteSummary,
    #[serde(default)]
    pub summaries: Vec<MinuteInterval>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MinuteSummary {
    pub phrase: String,
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub type_id: Option<i32>,
}

/// A span of minutes with the same precipitation conditions.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MinuteInterval {
    pub start_minute: i32,
    pub end_minute: i32,
    pub count_minute: Option<i32>,
    pub minute_text: Option<String>,
    pub minutes_text: Option<String>,
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub type_id: Option<i32>,
    pub widget_phrase: Option<String>,
    pub short_phrase: Option<String>,
    pub brief_phrase: Option<String>,
    pub long_phrase: Option<String>,
    pub icon_code: Option<i32>,
}

impl MinuteInterval {
    /// The most descriptive phrase available.
    pub fn phrase(&self) -> &str {
        [
            &self.short_phrase,
            &self.brief_phrase,
            &self.long_phrase,
            &self.widget_phrase,
            &self.minutes_text,
        ]
        .into_iter()
        .find_map(|p| p.as_deref())
        .unwrap_or("")
    }
}

/// Radar reflectivity color: `/forecasts/v1/minute/colors`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DbzColor {
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub dbz: Option<f64>,
    pub red: Option<u8>,
    pub green: Option<u8>,
    pub blue: Option<u8>,
    pub hex: Option<String>,
}

/// Simplified color band: `/forecasts/v1/minute/colors/simple`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SimpleDbzColor {
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub threshold: Option<Value>,
    pub start_dbz: Option<f64>,
    pub end_dbz: Option<f64>,
    pub red: Option<u8>,
    pub green: Option<u8>,
    pub blue: Option<u8>,
    pub hex: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
