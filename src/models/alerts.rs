//! Alerts and Imagery models (PascalCase JSON).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A phrase in the requested language and in English.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LocalizedText {
    pub localized: Option<String>,
    pub english: Option<String>,
}

impl LocalizedText {
    pub fn best(&self) -> &str {
        self.localized
            .as_deref()
            .or(self.english.as_deref())
            .unwrap_or("")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AlertColor {
    pub name: Option<String>,
    pub red: Option<u8>,
    pub green: Option<u8>,
    pub blue: Option<u8>,
    pub hex: Option<String>,
}

/// One area an alert covers, with its validity window.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AlertArea {
    pub name: Option<String>,
    pub issued_time: Option<String>,
    pub epoch_issued_time: Option<i64>,
    pub start_time: Option<String>,
    pub epoch_start_time: Option<i64>,
    pub end_time: Option<String>,
    pub epoch_end_time: Option<i64>,
    pub last_action: Option<LocalizedText>,
    pub text: Option<String>,
    pub language_code: Option<String>,
    pub summary: Option<String>,
}

/// A government-issued severe weather alert.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Alert {
    pub country_code: Option<String>,
    #[serde(rename = "AlertID")]
    pub alert_id: Option<Value>,
    pub description: Option<LocalizedText>,
    pub category: Option<String>,
    /// 1 is the highest priority.
    pub priority: Option<i32>,
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    #[serde(rename = "TypeID")]
    pub type_id: Option<Value>,
    pub class: Option<String>,
    pub level: Option<String>,
    pub alarm_level: Option<String>,
    pub color: Option<AlertColor>,
    pub source: Option<String>,
    pub source_id: Option<Value>,
    /// Must be displayed with the alert when present.
    pub disclaimer: Option<String>,
    pub have_ready_statements: Option<bool>,
    pub text: Option<String>,
    #[serde(default)]
    pub area: Vec<AlertArea>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MapImage {
    pub date: Option<String>,
    pub url: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MapImageSet {
    pub size: Option<String>,
    #[serde(default)]
    pub images: Vec<MapImage>,
}

/// Radar and satellite image URLs for a location. Radar is not available everywhere.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ImageryMaps {
    pub radar: Option<MapImageSet>,
    pub satellite: Option<MapImageSet>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
