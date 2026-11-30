//! Daily and hourly forecast models.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use super::common::{Measurement, Wind};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DailyForecastResponse {
    pub headline: Headline,
    pub daily_forecasts: Vec<DailyForecast>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Headline {
    pub effective_date: Option<String>,
    pub effective_epoch_date: Option<i64>,
    pub severity: Option<i32>,
    pub text: String,
    pub category: Option<String>,
    pub end_date: Option<String>,
    pub end_epoch_date: Option<i64>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct MinMax {
    pub minimum: Measurement,
    pub maximum: Measurement,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Sun {
    pub rise: Option<String>,
    pub epoch_rise: Option<i64>,
    pub set: Option<String>,
    pub epoch_set: Option<i64>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Moon {
    pub rise: Option<String>,
    pub epoch_rise: Option<i64>,
    pub set: Option<String>,
    pub epoch_set: Option<i64>,
    pub phase: Option<String>,
    pub age: Option<i32>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AirAndPollen {
    pub name: Option<String>,
    pub value: Option<f64>,
    pub category: Option<String>,
    pub category_value: Option<i32>,
    #[serde(rename = "Type")]
    pub kind: Option<String>,
}

/// Day or night half of a daily forecast.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DayPart {
    pub icon: i32,
    pub icon_phrase: String,
    pub has_precipitation: Option<bool>,
    pub precipitation_type: Option<String>,
    pub precipitation_intensity: Option<String>,
    pub short_phrase: Option<String>,
    pub long_phrase: Option<String>,
    pub precipitation_probability: Option<i32>,
    pub thunderstorm_probability: Option<i32>,
    pub rain_probability: Option<i32>,
    pub snow_probability: Option<i32>,
    pub ice_probability: Option<i32>,
    pub wind: Option<Wind>,
    pub wind_gust: Option<Wind>,
    pub total_liquid: Option<Measurement>,
    pub rain: Option<Measurement>,
    pub snow: Option<Measurement>,
    pub ice: Option<Measurement>,
    pub hours_of_precipitation: Option<f64>,
    pub hours_of_rain: Option<f64>,
    pub hours_of_snow: Option<f64>,
    pub hours_of_ice: Option<f64>,
    pub cloud_cover: Option<i32>,
    pub relative_humidity: Option<Value>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct DailyForecast {
    pub date: String,
    pub epoch_date: Option<i64>,
    pub sun: Option<Sun>,
    pub moon: Option<Moon>,
    pub temperature: MinMax,
    pub real_feel_temperature: Option<MinMax>,
    pub real_feel_temperature_shade: Option<MinMax>,
    pub hours_of_sun: Option<f64>,
    pub air_and_pollen: Option<Vec<AirAndPollen>>,
    pub day: DayPart,
    pub night: DayPart,
    pub sources: Option<Vec<String>>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct HourlyForecast {
    pub date_time: String,
    pub epoch_date_time: Option<i64>,
    pub weather_icon: Option<i32>,
    pub icon_phrase: Option<String>,
    pub has_precipitation: Option<bool>,
    pub precipitation_type: Option<String>,
    pub precipitation_intensity: Option<String>,
    pub is_daylight: Option<bool>,
    pub temperature: Option<Measurement>,
    pub real_feel_temperature: Option<Measurement>,
    pub dew_point: Option<Measurement>,
    pub wind: Option<Wind>,
    pub wind_gust: Option<Wind>,
    pub relative_humidity: Option<i32>,
    pub visibility: Option<Measurement>,
    pub ceiling: Option<Measurement>,
    #[serde(rename = "UVIndex")]
    pub uv_index: Option<i32>,
    #[serde(rename = "UVIndexText")]
    pub uv_index_text: Option<String>,
    pub precipitation_probability: Option<i32>,
    pub thunderstorm_probability: Option<i32>,
    pub rain_probability: Option<i32>,
    pub snow_probability: Option<i32>,
    pub ice_probability: Option<i32>,
    pub total_liquid: Option<Measurement>,
    pub rain: Option<Measurement>,
    pub snow: Option<Measurement>,
    pub ice: Option<Measurement>,
    pub cloud_cover: Option<i32>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
