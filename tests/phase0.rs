//! Phase 0 acceptance tests: transport, auth, errors, cache, report.

mod common;

use chrono::{TimeZone, Utc};
use clima::client::DEFAULT_BASE_URL;
use clima::params::Days;
use clima::report::{self, City, Country, ReportOptions};
use clima::{AccuWeatherClient, AuthScheme, Error};
use common::*;
use std::io::Write as _;
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

const DAILY_PATH: &str = "/forecasts/v1/daily/1day/349269";

fn daily_ok() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(fixture("daily_1day.json"), "application/json")
}

// AC-P0-1
#[test]
fn default_base_url_is_https() {
    assert_eq!(DEFAULT_BASE_URL, "https://dataservice.accuweather.com");
    let src =
        std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/client.rs")).unwrap();
    assert!(
        !src.contains("\"http://"),
        "client.rs must not build http:// URLs"
    );
}

// AC-P0-2, AC-P0-4
#[tokio::test]
async fn key_is_sent_as_bearer_header_with_gzip_and_never_as_query() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(DAILY_PATH))
        .and(header(
            "authorization",
            format!("Bearer {TEST_KEY}").as_str(),
        ))
        .respond_with(daily_ok())
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();

    let requests = server.received_requests().await.unwrap();
    let req: &Request = &requests[0];
    assert!(req.url.query_pairs().all(|(k, _)| k != "apikey"));
    assert!(!req.url.as_str().contains(TEST_KEY));
    let enc = req
        .headers
        .get("accept-encoding")
        .unwrap()
        .to_str()
        .unwrap();
    assert!(enc.contains("gzip"), "Accept-Encoding was {enc}");
}

#[tokio::test]
async fn raw_auth_scheme_sends_bare_key() {
    let server = MockServer::start().await;
    Mock::given(header("authorization", TEST_KEY))
        .respond_with(daily_ok())
        .expect(1)
        .mount(&server)
        .await;
    let c = AccuWeatherClient::builder()
        .api_key(TEST_KEY)
        .auth_scheme(AuthScheme::Raw)
        .base_url(server.uri())
        .build()
        .unwrap();
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
}

// AC-P0-4
#[tokio::test]
async fn gzip_body_is_decompressed() {
    let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    enc.write_all(fixture("daily_1day.json").as_bytes())
        .unwrap();
    let gz = enc.finish().unwrap();

    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-encoding", "gzip")
                .set_body_raw(gz, "application/json"),
        )
        .mount(&server)
        .await;
    let w = client(&server)
        .forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    assert_eq!(w.headline.text, "Chaparrones esta tarde");
}

// AC-P0-6
#[test]
fn missing_api_key_is_a_config_error() {
    let err = AccuWeatherClient::builder().build().unwrap_err();
    assert!(matches!(err, Error::Config(_)));
    assert!(err.to_string().contains("ACCUWEATHER_API_KEY"));
    assert!(AccuWeatherClient::builder().api_key("  ").build().is_err());
}

// AC-P0-9, AC-P0-10
#[tokio::test]
async fn http_errors_map_to_variants() {
    type Check = fn(&Error) -> bool;
    let cases: &[(u16, Check)] = &[
        (400, |e| matches!(e, Error::BadRequest(_))),
        (401, |e| matches!(e, Error::Unauthorized(_))),
        (403, |e| matches!(e, Error::PlanLimit(_))),
        (404, |e| matches!(e, Error::NotFound(_))),
        (429, |e| matches!(e, Error::RateLimited(_))),
        (500, |e| matches!(e, Error::Server { status: 500, .. })),
    ];
    for (status, check) in cases {
        let server = MockServer::start().await;
        Mock::given(path(DAILY_PATH))
            .respond_with(ResponseTemplate::new(*status).set_body_raw(
                r#"{"Code":"SomeCode","Message":"Some message"}"#,
                "application/problem+json",
            ))
            .mount(&server)
            .await;
        let err = client(&server)
            .forecasts()
            .daily("349269", Days::One, false)
            .await
            .unwrap_err();
        assert!(check(&err), "status {status} gave {err:?}");
        assert!(err.to_string().contains("SomeCode - Some message"), "{err}");
        assert!(!err.to_string().contains(TEST_KEY));
    }
}

// AC-P0-9 (Decode)
#[tokio::test]
async fn malformed_body_is_a_decode_error_naming_the_endpoint() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(ResponseTemplate::new(200).set_body_raw("{\"oops\":", "application/json"))
        .mount(&server)
        .await;
    let err = client(&server)
        .forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Decode { .. }));
    assert!(err.to_string().contains(DAILY_PATH));
}

// AC-P0-12
#[tokio::test]
async fn fresh_cache_entry_avoids_second_request() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(daily_ok().insert_header("expires", "Fri, 01 Jan 2100 00:00:00 GMT"))
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let c = cached_client(&server, dir.path());
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    let again = c
        .forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    assert_eq!(again.headline.text, "Chaparrones esta tarde");
}

// AC-P0-13
#[tokio::test]
async fn expired_entry_is_refetched() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(daily_ok().insert_header("expires", "Thu, 30 Aug 2012 14:56:34 GMT"))
        .expect(2)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let c = cached_client(&server, dir.path());
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
}

// AC-P0-14
#[tokio::test]
async fn missing_expires_uses_group_ttl() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(daily_ok())
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let c = cached_client(&server, dir.path());
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();

    // The stored expiry is roughly now + the daily TTL (6h).
    let entry = std::fs::read_dir(dir.path())
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let v: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(entry).unwrap()).unwrap();
    let exp: chrono::DateTime<Utc> = v["expires_at"].as_str().unwrap().parse().unwrap();
    let delta = exp - Utc::now();
    assert!(
        delta > chrono::Duration::hours(5) && delta <= chrono::Duration::hours(6),
        "{delta}"
    );
}

// AC-P0-15
#[tokio::test]
async fn different_params_are_cached_separately() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(daily_ok())
        .expect(2)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    let c = cached_client(&server, dir.path());
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    c.forecasts()
        .daily("349269", Days::One, true)
        .await
        .unwrap();
}

// AC-P0-16, AC-GEN-3
#[tokio::test]
async fn cache_never_contains_the_api_key() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(daily_ok())
        .expect(1)
        .mount(&server)
        .await;
    let dir = tempfile::tempdir().unwrap();
    cached_client(&server, dir.path())
        .forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    // A different key reuses the same entry: the key is not part of the cache key.
    let other = AccuWeatherClient::builder()
        .api_key("another-key")
        .base_url(server.uri())
        .cache(Some(clima::Cache::new(dir.path())))
        .build()
        .unwrap();
    other
        .forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    assert_not_in_dir(dir.path(), TEST_KEY);
}

// AC-P0-17
#[tokio::test]
async fn no_cache_always_hits_the_server_and_writes_nothing() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(daily_ok())
        .expect(2)
        .mount(&server)
        .await;
    let c = client(&server); // no cache configured == --no-cache
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
    c.forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
}

// Language and metric are sent from client settings.
#[tokio::test]
async fn language_and_metric_are_sent() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .and(query_param("language", "es-es"))
        .and(query_param("metric", "true"))
        .respond_with(daily_ok())
        .expect(1)
        .mount(&server)
        .await;
    AccuWeatherClient::builder()
        .api_key(TEST_KEY)
        .base_url(server.uri())
        .language("es-es")
        .metric(true)
        .build()
        .unwrap()
        .forecasts()
        .daily("349269", Days::One, false)
        .await
        .unwrap();
}

fn report_setup() -> (Vec<Country>, ReportOptions, tempfile::TempDir) {
    let countries = vec![Country {
        name: "Uruguay".into(),
        flag: ":flag-uy:".into(),
        cities: vec![
            City {
                name: "Montevideo".into(),
                code: "349269".into(),
            },
            City {
                name: "Nowhere".into(),
                code: "000".into(),
            },
        ],
    }];
    let dir = tempfile::tempdir().unwrap();
    let opts = ReportOptions {
        legacy_cache_root: Some(dir.path().to_path_buf()),
        date: Utc.with_ymd_and_hms(2026, 11, 30, 12, 0, 0).unwrap(),
        with_current: false,
        with_alarms: false,
    };
    (countries, opts, dir)
}

// AC-P0-20, AC-P0-21, AC-P0-22
#[tokio::test]
async fn report_output_matches_original_format_and_continues_after_failure() {
    let server = MockServer::start().await;
    Mock::given(path(DAILY_PATH))
        .respond_with(daily_ok())
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path("/forecasts/v1/daily/1day/000"))
        .respond_with(ResponseTemplate::new(404))
        .mount(&server)
        .await;

    let (countries, opts, dir) = report_setup();
    let c = client(&server);
    let mut out = Vec::new();
    let summary = report::run(&c, &countries, &opts, &mut out).await.unwrap();
    let text = String::from_utf8(out).unwrap();

    let link = "http://www.accuweather.com/es/uy/montevideo/349269/daily-weather-forecast/349269?day=1&lang=es-es";
    let expected = format!(
        "Uruguay :flag-uy:\n\
         Montevideo\n\
         Chaparrones esta tarde\n\
         Máxima: 24 C| Mínima: 15.2 C\n\
         Día :sol_tras_nubes_lluvia: (Nublado con chubascos) | Noche :luna_llena_con_cara: (Mayormente despejado)\n\
         Más información: {link}\n\
         ***************************\n\
         Nowhere\n\
         No se pudo obtener el pronóstico: resource not found (HTTP 404)\n\
         ***************************\n\
         \n"
    );
    assert_eq!(text, expected);
    assert_eq!(summary.failed, 1);
    assert_eq!(summary.cities, 2);

    // The legacy cache file was written at YYYY/MM/DD/<code>.json...
    let legacy = dir.path().join("2026/11/30/349269.json");
    assert!(legacy.is_file());

    // ...and a second run reads it instead of calling the API (expect(1) above).
    let mut out2 = Vec::new();
    report::run(&c, &countries[..], &opts, &mut out2)
        .await
        .unwrap();
    assert!(String::from_utf8(out2)
        .unwrap()
        .contains("Chaparrones esta tarde"));
}

// AC-P0-21: a file written by version 0.1.0 is used without calling the API.
#[tokio::test]
async fn report_reads_files_from_old_version() {
    let server = MockServer::start().await; // no mocks: any request would 404
    let (_, opts, dir) = report_setup();
    let file = dir.path().join("2026/11/30/349269.json");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(
        &file,
        r#"{"Headline":{"Text":"Old"},"DailyForecasts":[{"Date":"d","Day":{"Icon":1,"IconPhrase":"Sol"},
        "Night":{"Icon":33,"IconPhrase":"Despejado"},"Temperature":{"Minimum":{"Value":10.0,"Unit":"C","UnitType":17},
        "Maximum":{"Value":20.5,"Unit":"C","UnitType":17}},"Link":"L"}]}"#,
    )
    .unwrap();
    let w = report::fetch_city(&client(&server), "349269", &opts)
        .await
        .unwrap();
    assert_eq!(w.headline.text, "Old");
    assert!(server.received_requests().await.unwrap().is_empty());
}
