//! Alarms API models.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::common::MetricImperial;

/// Alarms for one forecast day.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DailyAlarm {
    pub date: Option<String>,
    pub epoch_date: Option<i64>,
    #[serde(default)]
    pub alarms: Vec<Alarm>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One alarm: the forecast meets or exceeds a threshold for rain, snow, ice, sustained wind,
/// wind gust, or thunderstorm probability.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Alarm {
    pub alarm_type: String,
    /// Whole-day value.
    pub value: Option<MetricImperial>,
    pub day: Option<MetricImperial>,
    pub night: Option<MetricImperial>,
}
