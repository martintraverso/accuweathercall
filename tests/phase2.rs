//! Phase 2 acceptance tests: location indices, alarms, MinuteCast, extended forecasts, report
//! options, and the language lookup endpoints.

mod common;

use chrono::{TimeZone, Utc};
use clima::api::indices::{IndexRange, IndexSelector};
use clima::params::{AlarmDays, Days, Hours, IndexDays, IndexHours, LatLon};
use clima::report::{self, City, Country, ReportOptions};
use clima::{AccuWeatherClient, Error};
use common::*;
use std::process::{Command, Output};
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockBuilder, MockServer, ResponseTemplate};

fn ok(fixture_name: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(fixture(fixture_name), "application/json")
}

async fn serve(mock: MockBuilder, fixture_name: &str) -> (MockServer, AccuWeatherClient) {
    let server = MockServer::start().await;
    mock.respond_with(ok(fixture_name))
        .expect(1)
        .mount(&server)
        .await;
    let c = client(&server);
    (server, c)
}

fn get(p: &str) -> MockBuilder {
    Mock::given(method("GET")).and(path(p))
}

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

// ---------------------------------------------------------------- Indices

// AC-P2-IDX-1: daily indices for 1/5/10/15 days, all three forms.
#[tokio::test]
async fn daily_location_indices() {
    for days in IndexDays::ALL {
        let base = format!("/indices/v1/daily/{days}day/349269");
        let cases = [
            (IndexSelector::All, base.clone()),
            (IndexSelector::Group(1), format!("{base}/groups/1")),
            (IndexSelector::Index(29), format!("{base}/29")),
        ];
        for (sel, p) in cases {
            let (_s, c) = serve(get(&p), "indices.json").await;
            let list = c
                .indices()
                .for_location("349269", IndexRange::Daily(*days), sel, false)
                .await
                .unwrap_or_else(|e| panic!("{p}: {e}"));
            assert_eq!(list.len(), 1, "{p}");
        }
    }
}

// AC-P2-IDX-2: hourly indices for every range; all, by index, or grouped (groups=true).
// The docs have no /groups/{id} path for hourly indices, so a group ID is rejected.
#[tokio::test]
async fn hourly_location_indices() {
    for hours in IndexHours::ALL {
        let base = format!("/indices/v1/hourly/{hours}hour/349269");
        let range = IndexRange::Hourly(*hours);

        let (_s, c) = serve(
            get(&base).and(query_param_is_missing("groups")),
            "indices.json",
        )
        .await;
        c.indices()
            .for_location("349269", range, IndexSelector::All, false)
            .await
            .unwrap();

        let (_s, c) = serve(get(&format!("{base}/1")), "indices.json").await;
        c.indices()
            .for_location("349269", range, IndexSelector::Index(1), false)
            .await
            .unwrap();

        let (_s, c) = serve(
            get(&base).and(query_param("groups", "true")),
            "indices.json",
        )
        .await;
        c.indices()
            .for_location("349269", range, IndexSelector::Grouped, false)
            .await
            .unwrap();
    }

    let server = MockServer::start().await; // no mocks: a request would fail the assertion below
    let err = client(&server)
        .indices()
        .for_location(
            "349269",
            IndexRange::Hourly(IndexHours::One),
            IndexSelector::Group(1),
            false,
        )
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)));
    assert!(server.received_requests().await.unwrap().is_empty());
}

// AC-P2-IDX-3
#[tokio::test]
async fn index_value_and_category_ranges() {
    let (_s, c) = serve(get("/indices/v1/daily/1day/349269"), "indices.json").await;
    let idx = &c
        .indices()
        .for_location(
            "349269",
            IndexRange::Daily(IndexDays::One),
            IndexSelector::All,
            false,
        )
        .await
        .unwrap()[0];
    let value = idx.value.unwrap();
    let category = idx.category_value.unwrap();
    assert!((0.0..=10.0).contains(&value));
    assert!((1..=5).contains(&category));
    assert_eq!(idx.category.as_deref(), Some("Good"));
}

// ---------------------------------------------------------------- Alarms

// AC-P2-ALM-1
#[tokio::test]
async fn alarms_for_every_range() {
    for days in AlarmDays::ALL {
        let p = format!("/alarms/v1/{days}day/349269");
        let (_s, c) = serve(get(&p), "alarms.json").await;
        let list = c.alarms().daily("349269", *days).await.unwrap();
        assert_eq!(list.len(), 2, "{p}");
        let rain = &list[0].alarms[0];
        assert_eq!(rain.alarm_type, "Rain");
        assert_eq!(rain.value.as_ref().unwrap().metric.value, Some(25.4));
        assert_eq!(rain.day.as_ref().unwrap().metric.value, Some(20.3));
        assert_eq!(rain.night.as_ref().unwrap().imperial.value, Some(0.2));
        assert!(list[1].alarms.is_empty());
    }
}

// AC-P2-ALM-1/2: CLI output lists alarms, and an empty list says "No alarms." (not an error).
#[tokio::test]
async fn alarms_cli_output() {
    let server = MockServer::start().await;
    Mock::given(path("/alarms/v1/5day/1"))
        .respond_with(ok("alarms.json"))
        .mount(&server)
        .await;
    Mock::given(path("/alarms/v1/1day/2"))
        .respond_with(ok("alarms_empty.json"))
        .mount(&server)
        .await;

    let out = clima(&server, &["alarms", "1", "--days", "5"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("2026-11-30  Rain"), "{text}");
    assert!(text.contains("25.4 mm"), "{text}");
    assert!(text.contains("WindGust"), "{text}");
    assert!(text.contains("2026-12-01  no alarms"), "{text}");

    let out = clima(&server, &["alarms", "2"]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "No alarms.\n");
}

// ---------------------------------------------------------------- MinuteCast

// AC-P2-MC-1: default language is `en`; an explicit language is respected.
#[tokio::test]
async fn minutecast_language() {
    let at: LatLon = "-34.9,-56.16".parse().unwrap();
    let (_s, c) = serve(
        get("/forecasts/v1/minute")
            .and(query_param("q", "-34.9,-56.16"))
            .and(query_param("language", "en")),
        "minutecast.json",
    )
    .await;
    let f = c.minutecast().forecast(at, false).await.unwrap();
    assert_eq!(f.summary.phrase, "Light rain ending in 25 min");
    assert_eq!(f.summaries.len(), 2);

    let server = MockServer::start().await;
    Mock::given(path("/forecasts/v1/minute"))
        .and(query_param("language", "es-es"))
        .respond_with(ok("minutecast.json"))
        .expect(1)
        .mount(&server)
        .await;
    AccuWeatherClient::builder()
        .api_key(TEST_KEY)
        .base_url(server.uri())
        .language("es-es")
        .build()
        .unwrap()
        .minutecast()
        .forecast(at, false)
        .await
        .unwrap();
}

// AC-P2-MC-2
#[tokio::test]
async fn minutecast_colors() {
    let (_s, c) = serve(
        get("/forecasts/v1/minute/colors").and(query_param_is_missing("language")),
        "minute_colors.json",
    )
    .await;
    assert_eq!(
        c.minutecast().colors().await.unwrap()[0].hex.as_deref(),
        Some("#00C800")
    );

    let (_s, c) = serve(
        get("/forecasts/v1/minute/colors/simple"),
        "minute_colors_simple.json",
    )
    .await;
    assert_eq!(
        c.minutecast().simple_colors().await.unwrap()[0].end_dbz,
        Some(20.0)
    );
}

// AC-P2-MC-3: CLI prints the summary phrase and each interval with its minutes and phrase.
#[tokio::test]
async fn minutecast_cli_output() {
    let server = MockServer::start().await;
    Mock::given(path("/forecasts/v1/minute"))
        .respond_with(ok("minutecast.json"))
        .mount(&server)
        .await;
    let out = clima(&server, &["minutecast", "forecast", "-34.9,-56.16"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "Light rain ending in 25 min\n  min   0-24   Light rain\n  min  25-119  No precipitation\n"
    );
}

// ---------------------------------------------------------------- Extended forecasts

// AC-P2-FC-1
#[tokio::test]
async fn extended_forecast_ranges() {
    for days in [Days::Ten, Days::Fifteen] {
        let p = format!("/forecasts/v1/daily/{days}day/349269");
        let (_s, c) = serve(get(&p), "daily_1day.json").await;
        c.forecasts().daily("349269", days, false).await.unwrap();
    }
    for hours in [Hours::SeventyTwo, Hours::OneTwenty] {
        let p = format!("/forecasts/v1/hourly/{hours}hour/349269");
        let (_s, c) = serve(get(&p), "hourly.json").await;
        c.forecasts().hourly("349269", hours, false).await.unwrap();
    }
}

// AC-P2-FC-2: a 403 tells the user which plan the endpoint needs.
#[tokio::test]
async fn plan_limit_names_the_required_plan() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(403))
        .mount(&server)
        .await;
    let cases = [
        (vec!["forecast", "daily", "1", "--days", "15"], "Elite"),
        (vec!["forecast", "daily", "1", "--days", "10"], "Prime"),
        (vec!["forecast", "hourly", "1", "--hours", "72"], "Prime"),
        (vec!["forecast", "hourly", "1", "--hours", "120"], "Elite"),
        (vec!["minutecast", "forecast", "1,1"], "MinuteCast"),
    ];
    for (args, plan) in cases {
        let out = clima(&server, &args);
        assert!(!out.status.success());
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains("hint:") && err.contains(plan),
            "{args:?}: {err}"
        );
    }
}

// ---------------------------------------------------------------- Report options

fn one_city() -> Vec<Country> {
    vec![Country {
        name: "Uruguay".into(),
        flag: ":flag-uy:".into(),
        cities: vec![City {
            name: "Montevideo".into(),
            code: "349269".into(),
        }],
    }]
}

fn opts(with_current: bool, with_alarms: bool) -> ReportOptions {
    ReportOptions {
        legacy_cache_root: None,
        date: Utc.with_ymd_and_hms(2026, 11, 30, 12, 0, 0).unwrap(),
        with_current,
        with_alarms,
    }
}

async fn report_server() -> MockServer {
    let server = MockServer::start().await;
    Mock::given(path("/forecasts/v1/daily/1day/349269"))
        .respond_with(ok("daily_1day.json"))
        .mount(&server)
        .await;
    Mock::given(path("/currentconditions/v1/349269"))
        .respond_with(ok("current.json"))
        .mount(&server)
        .await;
    Mock::given(path("/alarms/v1/1day/349269"))
        .respond_with(ok("alarms.json"))
        .mount(&server)
        .await;
    server
}

async fn run_report(server: &MockServer, o: &ReportOptions) -> String {
    let mut out = Vec::new();
    report::run(&client(server), &one_city(), o, &mut out)
        .await
        .unwrap();
    String::from_utf8(out).unwrap()
}

// AC-P2-RPT-1, AC-P2-RPT-2
#[tokio::test]
async fn report_with_current_and_alarms() {
    let server = report_server().await;
    let text = run_report(&server, &opts(true, true)).await;
    let lines: Vec<&str> = text.lines().collect();
    // Extra lines go between Día/Noche and "Más información".
    assert!(lines[4].starts_with("Día "), "{text}");
    assert_eq!(lines[5], "Ahora: 23.1 C :soleado:, Mostly sunny");
    assert_eq!(lines[6], "Alarmas: Rain 25.4 mm, WindGust 70.4 km/h");
    assert!(lines[7].starts_with("Más información: "), "{text}");
}

// AC-P2-RPT-3: without the options, no extra calls and no extra lines.
#[tokio::test]
async fn report_without_options_makes_no_extra_calls() {
    let server = report_server().await;
    let text = run_report(&server, &opts(false, false)).await;
    assert!(!text.contains("Ahora:") && !text.contains("Alarmas:"));
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
}

// A failing extra call doesn't fail the city.
#[tokio::test]
async fn report_extra_line_failure_is_reported_inline() {
    let server = MockServer::start().await;
    Mock::given(path("/forecasts/v1/daily/1day/349269"))
        .respond_with(ok("daily_1day.json"))
        .mount(&server)
        .await;
    Mock::given(path("/alarms/v1/1day/349269"))
        .respond_with(ok("alarms_empty.json"))
        .mount(&server)
        .await;
    // No mock for current conditions: 404.
    let mut out = Vec::new();
    let summary = report::run(&client(&server), &one_city(), &opts(true, true), &mut out)
        .await
        .unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(
        text.contains("Ahora: no disponible (resource not found (HTTP 404))"),
        "{text}"
    );
    assert!(text.contains("Alarmas: ninguna"), "{text}");
    assert_eq!(summary.failed, 0);
}

// ---------------------------------------------------------------- Languages (new endpoints)

#[tokio::test]
async fn language_code_and_id_lookups() {
    let server = MockServer::start().await;
    Mock::given(path("/translations/v1/languages/code/es-es"))
        .and(query_param_is_missing("language"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("3", "application/json"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/translations/v1/languages/id/3"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("\"es-es\"", "application/json"))
        .expect(1)
        .mount(&server)
        .await;
    let c = client(&server);
    assert_eq!(c.translations().language_id("es-es").await.unwrap(), 3);
    assert_eq!(c.translations().language_code(3).await.unwrap(), "es-es");
}
