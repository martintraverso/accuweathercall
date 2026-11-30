//! Types shared by several API groups (PascalCase JSON).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// A value with its unit, e.g. `{"Value": 24.0, "Unit": "C", "UnitType": 17}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Measurement {
    pub value: Option<f64>,
    pub unit: Option<String>,
    pub unit_type: Option<i32>,
    pub phrase: Option<String>,
}

/// The same measurement in metric and imperial units.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MetricImperial {
    pub metric: Measurement,
    pub imperial: Measurement,
}

/// Forecast endpoints return a single unit; current conditions return both. `Both` is tried
/// first and requires `Metric` and `Imperial`, so a single measurement never matches it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Quantity {
    Both(MetricImperial),
    Single(Measurement),
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Direction {
    pub degrees: Option<f64>,
    pub localized: Option<String>,
    pub english: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Wind {
    pub speed: Option<Quantity>,
    pub direction: Option<Direction>,
}

/// A region or country: `{"ID": "SAM", "LocalizedName": "South America", ...}`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Area {
    #[serde(rename = "ID")]
    pub id: Option<String>,
    pub localized_name: Option<String>,
    pub english_name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AdministrativeArea {
    #[serde(rename = "ID")]
    pub id: Option<String>,
    pub localized_name: Option<String>,
    pub english_name: Option<String>,
    pub level: Option<i32>,
    pub localized_type: Option<String>,
    pub english_type: Option<String>,
    #[serde(rename = "CountryID")]
    pub country_id: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TimeZone {
    pub code: Option<String>,
    pub name: Option<String>,
    pub gmt_offset: Option<f64>,
    pub is_daylight_saving: Option<bool>,
    pub next_offset_change: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct GeoPosition {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub elevation: Option<MetricImperial>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LocationRef {
    pub key: Option<String>,
    pub localized_name: Option<String>,
    pub english_name: Option<String>,
}

/// Full location object returned by search, geoposition, IP, key lookup, and lists.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Location {
    pub version: Option<i32>,
    pub key: String,
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub rank: Option<i32>,
    pub localized_name: Option<String>,
    pub english_name: Option<String>,
    pub primary_postal_code: Option<String>,
    pub region: Option<Area>,
    pub country: Option<Area>,
    pub administrative_area: Option<AdministrativeArea>,
    pub time_zone: Option<TimeZone>,
    pub geo_position: Option<GeoPosition>,
    pub is_alias: Option<bool>,
    pub parent_city: Option<LocationRef>,
    pub supplemental_admin_areas: Option<Vec<Value>>,
    pub data_sets: Option<Vec<String>>,
    pub details: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// Short location object returned by autocomplete.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct LocationBase {
    pub version: Option<i32>,
    pub key: String,
    #[serde(rename = "Type")]
    pub kind: Option<String>,
    pub rank: Option<i32>,
    pub localized_name: Option<String>,
    pub country: Option<Area>,
    pub administrative_area: Option<AdministrativeArea>,
}
