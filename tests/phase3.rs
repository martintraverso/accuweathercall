//! Phase 3 acceptance tests: alerts, imagery, tropical, lightning.

mod common;

use clima::api::lightning::{BoundingBox, HistoricalQuery};
use clima::api::tropical::{ForecastOptions, PositionOptions, StormId};
use clima::params::{Basin, LatLon, LightningInterval, MapSize, StrikeType};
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

fn ll(s: &str) -> LatLon {
    s.parse().unwrap()
}

/// Asserts that `server` received no requests (validation happened first).
async fn assert_no_requests(server: &MockServer) {
    assert!(server.received_requests().await.unwrap().is_empty());
}

// ---------------------------------------------------------------- Alerts

// AC-P3-ALR-1
#[tokio::test]
async fn alerts_decode() {
    let (_s, c) = serve(get("/alerts/v1/349727"), "alerts.json").await;
    let alerts = c.alerts().for_location("349727", false).await.unwrap();
    let a = &alerts[0];
    assert_eq!(a.description.as_ref().unwrap().best(), "Flood Warning");
    assert_eq!(a.category.as_deref(), Some("FLOOD"));
    assert_eq!(a.priority, Some(2));
    assert_eq!(a.color.as_ref().unwrap().hex.as_deref(), Some("#00FF00"));
    let area = &a.area[0];
    assert_eq!(area.name.as_deref(), Some("Kings County"));
    assert_eq!(area.epoch_start_time, Some(1796050800));
    assert_eq!(area.end_time.as_deref(), Some("2026-12-01T10:00:00-05:00"));
    assert_eq!(area.last_action.as_ref().unwrap().best(), "New");
}

// AC-P3-ALR-1, AC-P3-ALR-2, AC-P3-ALR-3
#[tokio::test]
async fn alerts_cli_shows_disclaimer_and_handles_empty() {
    let server = MockServer::start().await;
    Mock::given(path("/alerts/v1/1"))
        .respond_with(ok("alerts.json"))
        .mount(&server)
        .await;
    Mock::given(path("/alerts/v1/2"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("[]", "application/json"))
        .mount(&server)
        .await;

    let out = clima(&server, &["alerts", "1"]);
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(
        text.starts_with("Flood Warning [priority 2, FLOOD, Lime]"),
        "{text}"
    );
    assert!(
        text.contains("Kings County: 2026-11-30T10:00:00-05:00 -> 2026-12-01T10:00:00-05:00"),
        "{text}"
    );
    assert!(
        text.contains(
            "Disclaimer: Alert information provided by the U.S. National Weather Service."
        ),
        "{text}"
    );

    let out = clima(&server, &["alerts", "2"]);
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout), "No active alerts.\n");
}

// ---------------------------------------------------------------- Imagery

// AC-P3-IMG-1
#[tokio::test]
async fn imagery_sizes() {
    for size in MapSize::ALL {
        let p = format!("/imagery/v1/maps/radsat/{size}/349727");
        let (_s, c) = serve(get(&p), "imagery.json").await;
        let maps = c.imagery().maps("349727", *size).await.unwrap();
        assert_eq!(
            maps.radar.unwrap().images[0].url,
            "https://example.test/radar1.png"
        );
    }
    assert!("800x600".parse::<MapSize>().is_err());
}

// AC-P3-IMG-2: a missing radar is not an error.
#[tokio::test]
async fn imagery_without_radar() {
    let server = MockServer::start().await;
    Mock::given(path("/imagery/v1/maps/radsat/640x480/1"))
        .respond_with(ok("imagery_no_radar.json"))
        .mount(&server)
        .await;
    let out = clima(&server, &["imagery", "1"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "Radar: not available for this location\n\
         Satellite (640x480):\n  2026-11-30T15:00:00Z  https://example.test/sat1.png\n"
    );
}

// ---------------------------------------------------------------- Tropical

const T: &str = "/tropical/v1/gov/storms";

fn ida() -> StormId {
    StormId {
        year: 2026,
        basin: Basin::AL,
        gov_id: 9,
    }
}

// AC-P3-TRP-1: active (3), storms (3), statuses (2).
#[tokio::test]
async fn tropical_lists_and_single_storms() {
    let (_s, c) = serve(
        get(&format!("{T}/active")).and(query_param_is_missing("language")),
        "storms.json",
    )
    .await;
    assert_eq!(
        c.tropical().active(None).await.unwrap()[0]
            .event_key
            .as_deref(),
        Some("AL092026")
    );

    let (_s, c) = serve(get(&format!("{T}/active/AL")), "storms.json").await;
    assert_eq!(
        c.tropical().active(Some(Basin::AL)).await.unwrap()[0].gov_id,
        Some(9)
    );

    let (_s, c) = serve(get(&format!("{T}/active/AL/9")), "storm.json").await;
    assert_eq!(
        c.tropical()
            .active_storm(Basin::AL, 9)
            .await
            .unwrap()
            .name
            .as_deref(),
        Some("Ida")
    );

    let (_s, c) = serve(get(&format!("{T}/2026")), "storms.json").await;
    let storms = c.tropical().storms(2026, None, false).await.unwrap();
    assert_eq!(storms[0].basin_id.as_deref(), Some("AL"));
    // Fields not modelled are kept.
    assert!(storms[0].extra.contains_key("links"));

    let (_s, c) = serve(get(&format!("{T}/2026/EP")), "storms.json").await;
    c.tropical()
        .storms(2026, Some(Basin::EP), false)
        .await
        .unwrap();

    let (_s, c) = serve(
        get(&format!("{T}/2026/AL/9")).and(query_param("details", "true")),
        "storm.json",
    )
    .await;
    assert_eq!(
        c.tropical().storm(ida(), true).await.unwrap().year,
        Some(2026)
    );

    let (_s, c) = serve(get(&format!("{T}/statuses")), "storm_statuses.json").await;
    let st = c.tropical().statuses(None, false).await.unwrap();
    assert_eq!(st[0].status.as_deref(), Some("Hurricane - Category 1"));
    assert!(st[0].sustained_winds.is_some());

    let (_s, c) = serve(get(&format!("{T}/statuses/NI")), "storm_statuses.json").await;
    c.tropical().statuses(Some(Basin::NI), false).await.unwrap();
}

// AC-P3-TRP-1, AC-P3-TRP-3: positions, current position, forecasts, and their options.
#[tokio::test]
async fn tropical_positions_and_forecasts() {
    let (_s, c) = serve(
        get(&format!("{T}/2026/AL/9/positions"))
            .and(query_param("includeLandmarks", "true"))
            .and(query_param_is_missing("radiiGeometry")),
        "storm_positions.json",
    )
    .await;
    let positions = c
        .tropical()
        .positions(ida(), PositionOptions::default())
        .await
        .unwrap();
    assert_eq!(
        positions[0].localized_status.as_deref(),
        Some("Huracán - Categoría 1")
    );
    assert_eq!(positions[0].position.as_ref().unwrap()["Latitude"], 25.1);

    let opts = PositionOptions {
        details: true,
        include_landmarks: false,
        radii_geometry: true,
    };
    let (_s, c) = serve(
        get(&format!("{T}/2026/AL/9/positions/current"))
            .and(query_param("includeLandmarks", "false"))
            .and(query_param("radiiGeometry", "true"))
            .and(query_param("details", "true")),
        "storm_position.json",
    )
    .await;
    let current = c.tropical().current_position(ida(), opts).await.unwrap();
    assert_eq!(current.landmark_references.unwrap().len(), 1);

    let (_s, c) = serve(
        get(&format!("{T}/2026/AL/9/forecasts")).and(query_param("windowGeometry", "true")),
        "storm_forecasts.json",
    )
    .await;
    let opts = ForecastOptions {
        window_geometry: true,
        ..Default::default()
    };
    let f = c.tropical().forecasts(ida(), opts).await.unwrap();
    assert_eq!(f[0].epoch_initialized_date_time, Some(1796054400));
    assert!(f[0].window.is_some());
}

// AC-P3-TRP-2
#[test]
fn basins_are_an_enum() {
    assert_eq!(Basin::ALL.len(), 7);
    assert!("XX".parse::<Basin>().is_err());
}

// ---------------------------------------------------------------- Lightning

// AC-P3-LTN-1
#[tokio::test]
async fn lightning_forecast_and_coverage() {
    let (_s, c) = serve(
        get("/lightning/v1/forecasts/geoposition").and(query_param("q", "40,-100")),
        "lightning_forecast.json",
    )
    .await;
    let f = c.lightning().forecast(ll("40,-100")).await.unwrap();
    assert_eq!(f.forecasts.len(), 2);
    assert_eq!(f.forecasts[1].probability, Some(40.0));

    let server = MockServer::start().await;
    let err = client(&server)
        .lightning()
        .forecast(ll("-34.9,-56.16"))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidInput(_)), "{err}");
    assert_no_requests(&server).await;
}

// AC-P3-LTN-2
#[tokio::test]
async fn lightning_recent() {
    for interval in LightningInterval::ALL {
        let p = format!("/lightning/v1/{interval}min/geoposition/radius.geojson");
        let (_s, c) = serve(
            get(&p).and(query_param("distanceRadius", "60")),
            "lightning_strikes.json",
        )
        .await;
        let fc = c
            .lightning()
            .recent(ll("40,-100"), *interval, 60)
            .await
            .unwrap();
        let props = fc.features[0].properties.as_ref().unwrap();
        assert_eq!(props.strike_type.as_deref(), Some("cg"));
        assert_eq!(props.peak_current, Some(-12.5));
    }
    let server = MockServer::start().await;
    for radius in [0, 61] {
        let err = client(&server)
            .lightning()
            .recent(ll("40,-100"), LightningInterval::Fifteen, radius)
            .await
            .unwrap_err();
        assert!(matches!(err, Error::InvalidInput(_)));
    }
    assert_no_requests(&server).await;
}

// AC-P3-LTN-3
#[tokio::test]
async fn lightning_bounding_box() {
    let (_s, c) = serve(
        get("/lightning/v1/30min/geoposition/points.geojson")
            .and(query_param("upperLeft", "40.72,-80.01"))
            .and(query_param("lowerRight", "40.71,-70.99"))
            .and(query_param("offset", "1")),
        "lightning_strikes.json",
    )
    .await;
    let bbox = BoundingBox::new(ll("40.72,-80.01"), ll("40.71,-70.99")).unwrap();
    let fc = c
        .lightning()
        .bounding_box(bbox, LightningInterval::Thirty, Some(1))
        .await
        .unwrap();
    assert_eq!(fc.features.len(), 1);

    // Corners in the wrong order are rejected.
    assert!(BoundingBox::new(ll("40.71,-70.99"), ll("40.72,-80.01")).is_err());
}

fn hist_query() -> HistoricalQuery {
    HistoricalQuery {
        at: ll("40,-100"),
        start_date: "2026-08-25T00:00:00+00:00".into(),
        distance_radius: 10,
        strike_type: Some(StrikeType::CloudToGround),
        details: false,
    }
}

// AC-P3-LTN-4: required params, strike type, and validation.
#[tokio::test]
async fn lightning_historical_single_page() {
    let (_s, c) = serve(
        get("/lightning/v1/historical/geoposition/radius")
            .and(query_param("q", "40,-100"))
            .and(query_param("startDate", "2026-08-25T00:00:00+00:00"))
            .and(query_param("distanceRadius", "10"))
            .and(query_param("strikeType", "cg"))
            .and(query_param("offset", "0")),
        "lightning_hist_page0.json",
    )
    .await;
    let page = c.lightning().historical(&hist_query(), 0).await.unwrap();
    assert_eq!(page.total_count, Some(3));
    assert_eq!(page.lightning_summary.unwrap().cg_strikes, Some(2));

    let server = MockServer::start().await;
    let bad_date = HistoricalQuery {
        start_date: "2026-08-25".into(),
        ..hist_query()
    };
    assert!(client(&server)
        .lightning()
        .historical(&bad_date, 0)
        .await
        .is_err());
    let bad_radius = HistoricalQuery {
        distance_radius: 61,
        ..hist_query()
    };
    assert!(client(&server)
        .lightning()
        .historical(&bad_radius, 0)
        .await
        .is_err());
    assert_no_requests(&server).await;
}

// AC-P3-LTN-4: --all-pages follows offset pages until totalCount strikes are fetched.
#[tokio::test]
async fn lightning_historical_all_pages() {
    let server = MockServer::start().await;
    let p = "/lightning/v1/historical/geoposition/radius";
    Mock::given(path(p))
        .and(query_param("offset", "0"))
        .respond_with(ok("lightning_hist_page0.json"))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path(p))
        .and(query_param("offset", "1"))
        .respond_with(ok("lightning_hist_page1.json"))
        .expect(1)
        .mount(&server)
        .await;
    // 2 + 1 strikes = totalCount 3, so page 2 must not be requested (expect(1) above and no mock
    // for offset=2).
    let pages = client(&server)
        .lightning()
        .historical_all(&hist_query())
        .await
        .unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[1].page_count, Some(1));
}

// CLI wiring for lightning and tropical, plus the plan hint on 403.
#[tokio::test]
async fn phase3_cli_commands() {
    let server = MockServer::start().await;
    Mock::given(path("/lightning/v1/5min/geoposition/radius.geojson"))
        .respond_with(ok("lightning_strikes.json"))
        .mount(&server)
        .await;
    Mock::given(path("/tropical/v1/gov/storms/2026/AL/9/positions/current"))
        .respond_with(ok("storm_position.json"))
        .mount(&server)
        .await;
    Mock::given(path("/alerts/v1/403"))
        .respond_with(ResponseTemplate::new(403))
        .mount(&server)
        .await;

    let out = clima(
        &server,
        &["lightning", "recent", "40,-100", "--interval", "5"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("\"strikeType\": \"cg\""));

    let out = clima(
        &server,
        &["tropical", "positions", "2026", "AL", "9", "--current"],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("\"name\": \"Ida\""));

    let out = clima(&server, &["lightning", "forecast", "-34.9,-56.16"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("outside lightning forecast coverage"));

    let out = clima(&server, &["alerts", "403"]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("Prime"));
}
