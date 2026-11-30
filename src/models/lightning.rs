//! Lightning models (camelCase JSON and GeoJSON).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// Lightning probability for the next 2 hours in 10-minute intervals.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightningForecast {
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub init_date_time: Option<String>,
    #[serde(default)]
    pub forecasts: Vec<LightningForecastStep>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightningForecastStep {
    pub start_date_time: Option<String>,
    pub start_epoch_time: Option<i64>,
    pub probability: Option<f64>,
}

/// A GeoJSON FeatureCollection of lightning strikes.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StrikeCollection {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    #[serde(default)]
    pub features: Vec<StrikeFeature>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StrikeFeature {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub geometry: Option<Geometry>,
    pub properties: Option<StrikeProperties>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Geometry {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    /// `[longitude, latitude]` for points (GeoJSON order).
    pub coordinates: Option<Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StrikeProperties {
    pub id: Option<String>,
    pub date: Option<String>,
    pub source_id: Option<Value>,
    /// `ic` (in-cloud) or `cg` (cloud-to-ground).
    pub strike_type: Option<String>,
    pub peak_current: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LightningSummary {
    pub positive_strikes: Option<i64>,
    pub negative_strikes: Option<i64>,
    pub ic_strikes: Option<i64>,
    pub cg_strikes: Option<i64>,
    pub closest_strike: Option<StrikeCollection>,
}

/// One page (up to 5000 strikes) of historical lightning.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoricalLightning {
    /// The page shown (the request's `offset`), not the number of pages.
    pub page_count: Option<i64>,
    /// Strikes available for the whole query.
    pub total_count: Option<i64>,
    /// Strikes in this page.
    pub results_count: Option<i64>,
    pub lightning_summary: Option<LightningSummary>,
    pub lightning_strikes: Option<StrikeCollection>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
