//! Helpers for printing results.

use serde::Serialize;
use serde_json::Value;

/// Removes `null` object members recursively, so optional fields the API did not send are not
/// printed.
pub fn strip_nulls(value: Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.into_iter()
                .filter(|(_, v)| !v.is_null())
                .map(|(k, v)| (k, strip_nulls(v)))
                .collect(),
        ),
        Value::Array(items) => Value::Array(items.into_iter().map(strip_nulls).collect()),
        other => other,
    }
}

/// Pretty JSON without null members.
pub fn to_pretty_json<T: Serialize>(value: &T) -> serde_json::Result<String> {
    let value = serde_json::to_value(value)?;
    serde_json::to_string_pretty(&strip_nulls(value))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn strips_nested_nulls() {
        let v = json!({"a": null, "b": [{"c": null, "d": 1}]});
        assert_eq!(strip_nulls(v), json!({"b": [{"d": 1}]}));
    }
}
