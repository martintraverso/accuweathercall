//! Tropical cyclone models. The Tropical API uses camelCase at the top level and PascalCase in
//! some nested objects (e.g. `position.Latitude`), so nested objects are kept as JSON values.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A storm, as returned by the active and search endpoints.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Storm {
    pub year: Option<i32>,
    pub basin_id: Option<String>,
    pub depression_number: Option<i32>,
    pub name: Option<String>,
    pub is_active: Option<bool>,
    pub is_subtropical: Option<bool>,
    pub is_retired: Option<bool>,
    pub gov_id: Option<i32>,
    pub accu_id: Option<i64>,
    pub atcf_id: Option<String>,
    pub hurdat_id: Option<String>,
    /// `BBDDYYYY`.
    pub event_key: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Wind range of a storm status (e.g. "Hurricane Category 1").
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StormStatus {
    pub basin: Option<String>,
    pub status: Option<String>,
    pub sustained_winds: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A storm's position at one time.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StormPosition {
    pub name: Option<String>,
    pub status: Option<String>,
    pub localized_status: Option<String>,
    pub valid_date_time: Option<String>,
    pub valid_epoch_date_time: Option<i64>,
    pub position: Option<Value>,
    pub max_wind_gust: Option<Value>,
    pub sustained_wind: Option<Value>,
    pub minimum_pressure: Option<Value>,
    pub movement: Option<Value>,
    pub is_subtropical: Option<bool>,
    pub has_tropical_potential: Option<bool>,
    pub is_post_tropical: Option<bool>,
    pub landmark_references: Option<Vec<Value>>,
    pub wind_radii_summary: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// A forecast position of a storm.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StormForecast {
    pub status: Option<String>,
    pub localized_status: Option<String>,
    pub valid_date_time: Option<String>,
    pub valid_epoch_date_time: Option<i64>,
    pub initialized_date_time: Option<String>,
    pub epoch_initialized_date_time: Option<i64>,
    pub position: Option<Value>,
    pub max_wind_gust: Option<Value>,
    pub sustained_wind: Option<Value>,
    pub window: Option<Value>,
    pub wind_radii_summary: Option<Vec<Value>>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
