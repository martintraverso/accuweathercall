//! End-to-end tests of the `clima` binary against a mock server.

mod common;

use common::*;
use std::process::{Command, Output};
use wiremock::matchers::{header, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn clima(server: &MockServer, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_clima"))
        .args(args)
        .arg("--no-cache")
        .env("ACCUWEATHER_API_KEY", TEST_KEY)
        .env("ACCUWEATHER_BASE_URL", server.uri())
        .env_remove("ACCUWEATHER_AUTH_SCHEME")
        .output()
        .expect("binary runs")
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

// AC-P1-LOC-9: the search prints Key, name, admin area, and country.
#[tokio::test]
async fn locations_search_prints_a_table() {
    let server = MockServer::start().await;
    Mock::given(path("/locations/v1/search"))
        .and(query_param("q", "Montevideo"))
        .and(header(
            "authorization",
            format!("Bearer {TEST_KEY}").as_str(),
        ))
        .respond_with(
            ResponseTemplate::new(200).set_body_raw(fixture("locations.json"), "application/json"),
        )
        .mount(&server)
        .await;

    let out = clima(&server, &["locations", "search", "Montevideo"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert!(lines[0].starts_with("KEY"), "{text}");
    for col in ["NAME", "ADMIN AREA", "COUNTRY"] {
        assert!(lines[0].contains(col), "{text}");
    }
    for value in ["349269", "Montevideo", "Uruguay"] {
        assert!(lines[1].contains(value), "{text}");
    }

    // --json prints the full objects instead.
    let out = clima(&server, &["locations", "search", "Montevideo", "--json"]);
    let v: serde_json::Value = serde_json::from_str(&stdout(&out)).unwrap();
    assert_eq!(v[0]["Key"], "349269");
    assert!(v[0].get("PrimaryPostalCode").is_some());
}

// AC-P0-11, AC-P0-9: errors go to stderr with a non-zero exit code; the key is not printed.
#[tokio::test]
async fn api_error_exits_non_zero() {
    let server = MockServer::start().await;
    Mock::given(path("/currentconditions/v1/1"))
        .respond_with(ResponseTemplate::new(403).set_body_raw(
            r#"{"Code":"Forbidden","Message":"Plan limit"}"#,
            "application/json",
        ))
        .mount(&server)
        .await;
    let out = clima(&server, &["current", "get", "1"]);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("not included in your plan"), "{err}");
    assert!(err.contains("Forbidden - Plan limit"), "{err}");
    assert!(!err.contains(TEST_KEY) && !stdout(&out).contains(TEST_KEY));
}

// AC-P0-6: no key means a clear error and a non-zero exit code.
#[test]
fn missing_key_exits_non_zero() {
    let out = Command::new(env!("CARGO_BIN_EXE_clima"))
        .args(["forecast", "daily", "1", "--no-cache"])
        .env_remove("ACCUWEATHER_API_KEY")
        .output()
        .unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("ACCUWEATHER_API_KEY"));
}

// JSON commands print pretty JSON without nulls.
#[tokio::test]
async fn forecast_prints_json_without_nulls() {
    let server = MockServer::start().await;
    Mock::given(path("/forecasts/v1/daily/5day/1"))
        .and(query_param("metric", "true"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_raw(fixture("daily_5day_details.json"), "application/json"),
        )
        .mount(&server)
        .await;
    let out = clima(
        &server,
        &["forecast", "daily", "1", "--days", "5", "--metric"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = stdout(&out);
    assert!(!text.contains("null"), "{text}");
    let v: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(v["Headline"]["Text"], "Pleasant this weekend");
}
