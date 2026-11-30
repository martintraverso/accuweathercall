//! Translations API models.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct TranslationGroup {
    #[serde(rename = "ID")]
    pub id: i32,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Translation {
    pub language_code: Option<String>,
    pub phrase_code: Option<Value>,
    pub text: Option<String>,
    pub data_code: Option<Value>,
}

/// A supported language (`/translations/v1/languages`).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Language {
    #[serde(rename = "ID")]
    pub id: i32,
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub localized_name: Option<String>,
    /// Culture code, e.g. `en-us`.
    #[serde(rename = "ISO")]
    pub iso: Option<String>,
    pub language_type: Option<i32>,
    #[serde(rename = "MicroSoftName")]
    pub microsoft_name: Option<String>,
    #[serde(rename = "MicroSoftCode")]
    pub microsoft_code: Option<String>,
    pub time_stamp: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
