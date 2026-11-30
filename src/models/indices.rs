//! Indices API models.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

/// An index value for a location, e.g. "Running" with value 0-10 and category 1-5.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Index {
    pub name: Option<String>,
    #[serde(rename = "ID")]
    pub id: i32,
    pub ascending: Option<bool>,
    pub local_date_time: Option<String>,
    pub epoch_date_time: Option<i64>,
    pub value: Option<f64>,
    pub category: Option<String>,
    pub category_value: Option<i32>,
    pub text: Option<String>,
    pub mobile_link: Option<String>,
    pub link: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct IndexGroup {
    #[serde(rename = "ID")]
    pub id: i32,
    pub name: Option<String>,
    pub ascending: Option<bool>,
    pub description: Option<String>,
}

/// Metadata about one index.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct IndexInfo {
    #[serde(rename = "ID")]
    pub id: i32,
    pub name: Option<String>,
    pub ascending: Option<bool>,
    pub description: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
