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

/// A supported language. The languages page was not read; known fields are typed and the rest
/// are kept in `extra`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Language {
    #[serde(rename = "ID")]
    pub id: Option<i32>,
    pub language_code: Option<String>,
    #[serde(rename = "ISOCode")]
    pub iso_code: Option<String>,
    pub localized_name: Option<String>,
    pub name: Option<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}
