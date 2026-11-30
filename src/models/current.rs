//! Current conditions models.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::common::{Area, GeoPosition, MetricImperial, TimeZone, Wind};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct CurrentConditions {
    pub local_observation_date_time: Option<String>,
    pub epoch_time: Option<i64>,
    pub weather_text: Option<String>,
    pub weather_icon: Option<i32>,
    pub has_precipitation: Option<bool>,
    pub precipitation_type: Option<String>,
    pub is_day_time: Option<bool>,
    pub temperature: Option<MetricImperial>,
    pub real_feel_temperature: Option<MetricImperial>,
    pub real_feel_temperature_shade: Option<MetricImperial>,
    pub relative_humidity: Option<i32>,
    pub dew_point: Option<MetricImperial>,
    pub wind: Option<Wind>,
    pub wind_gust: Option<Wind>,
    #[serde(rename = "UVIndex")]
    pub uv_index: Option<i32>,
    #[serde(rename = "UVIndexText")]
    pub uv_index_text: Option<String>,
    pub visibility: Option<MetricImperial>,
    pub obstructions_to_visibility: Option<String>,
    pub cloud_cover: Option<i32>,
    pub ceiling: Option<MetricImperial>,
    pub pressure: Option<MetricImperial>,
    pub apparent_temperature: Option<MetricImperial>,
    pub wind_chill_temperature: Option<MetricImperial>,
    pub precip1hr: Option<MetricImperial>,
    pub photos: Option<Vec<Value>>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TopCityCurrentConditions {
    pub key: String,
    pub localized_name: Option<String>,
    pub english_name: Option<String>,
    pub country: Option<Area>,
    pub time_zone: Option<TimeZone>,
    pub geo_position: Option<GeoPosition>,
    pub local_observation_date_time: Option<String>,
    pub epoch_time: Option<i64>,
    pub weather_text: Option<String>,
    pub weather_icon: Option<i32>,
    pub has_precipitation: Option<bool>,
    pub precipitation_type: Option<String>,
    pub is_day_time: Option<bool>,
    pub temperature: Option<MetricImperial>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
