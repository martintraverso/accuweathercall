//! Phase 1 acceptance tests: locations, current conditions, forecasts, translations, index
//! metadata. Each test serves a fixture from `tests/fixtures/` and checks the request path,
//! the query parameters, and the decoded response.

mod common;

use clima::api::indices::{IndexRange, IndexSelector};
use clima::api::locations::{Scope, SearchKind, SearchOptions};
use clima::params::{Days, Hours, IndexDays, LatLon, TopCities};
use clima::AccuWeatherClient;
use common::*;
use wiremock::matchers::{method, path, query_param, query_param_is_missing};
use wiremock::{Mock, MockBuilder, MockServer, ResponseTemplate};

fn ok(fixture_name: &str) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_raw(fixture(fixture_name), "application/json")
}

/// Starts a server where `mock` must be hit exactly once with `fixture_name` as the response.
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

fn scope(c: Option<&str>, a: Option<&str>) -> Scope {
    Scope {
        country_code: c.map(Into::into),
        admin_code: a.map(Into::into),
    }
}

// ---------------------------------------------------------------- Locations

// AC-P1-LOC-1: all 10 text search variants hit their documented path with `q`.
#[tokio::test]
async fn text_search_variants() {
    let cases = [
        (SearchKind::Any, scope(None, None), "/locations/v1/search"),
        (
            SearchKind::Any,
            scope(Some("UY"), None),
            "/locations/v1/UY/search",
        ),
        (
            SearchKind::Any,
            scope(Some("UY"), Some("MO")),
            "/locations/v1/UY/MO/search",
        ),
        (
            SearchKind::Cities,
            scope(None, None),
            "/locations/v1/cities/search",
        ),
        (
            SearchKind::Cities,
            scope(Some("UY"), None),
            "/locations/v1/cities/UY/search",
        ),
        (
            SearchKind::Cities,
            scope(Some("UY"), Some("MO")),
            "/locations/v1/cities/UY/MO/search",
        ),
        (
            SearchKind::PostalCodes,
            scope(None, None),
            "/locations/v1/postalcodes/search",
        ),
        (
            SearchKind::PostalCodes,
            scope(Some("UY"), None),
            "/locations/v1/postalcodes/UY/search",
        ),
        (
            SearchKind::Poi,
            scope(Some("UY"), None),
            "/locations/v1/poi/UY/search",
        ),
        (
            SearchKind::Poi,
            scope(Some("UY"), Some("MO")),
            "/locations/v1/poi/UY/MO/search",
        ),
    ];
    for (kind, s, p) in cases {
        let (_server, c) =
            serve(get(p).and(query_param("q", "Montevideo")), "locations.json").await;
        let found = c
            .locations()
            .search(kind, "Montevideo", &s, &SearchOptions::default())
            .await
            .unwrap_or_else(|e| panic!("{p}: {e}"));
        assert_eq!(found[0].key, "349269", "{p}");
        assert_eq!(found[0].country.as_ref().unwrap().id.as_deref(), Some("UY"));
    }
}

// AC-P1-LOC-1: admin code without a country is sent as a query parameter.
#[tokio::test]
async fn admin_code_without_country_is_a_query_param() {
    let (_s, c) = serve(
        get("/locations/v1/cities/search").and(query_param("adminCode", "MO")),
        "locations.json",
    )
    .await;
    c.locations()
        .search(
            SearchKind::Cities,
            "x",
            &scope(None, Some("MO")),
            &SearchOptions::default(),
        )
        .await
        .unwrap();
}

// AC-P1-LOC-8: offset, alias, details, and POI type are passed through; unset ones are not sent.
#[tokio::test]
async fn search_options_are_passed_through() {
    let (_s, c) = serve(
        get("/locations/v1/poi/search")
            .and(query_param("offset", "25"))
            .and(query_param("alias", "1"))
            .and(query_param("details", "true"))
            .and(query_param("type", "airport")),
        "locations.json",
    )
    .await;
    let opts = SearchOptions {
        details: true,
        offset: Some(25),
        alias: Some(1),
        poi_type: Some("airport".into()),
    };
    c.locations()
        .search(SearchKind::Poi, "x", &Scope::default(), &opts)
        .await
        .unwrap();

    let (_s, c) = serve(
        get("/locations/v1/search")
            .and(query_param_is_missing("offset"))
            .and(query_param_is_missing("alias"))
            .and(query_param_is_missing("details")),
        "locations.json",
    )
    .await;
    c.locations()
        .search(
            SearchKind::Any,
            "x",
            &Scope::default(),
            &SearchOptions::default(),
        )
        .await
        .unwrap();
}

// AC-P1-LOC-2: all 6 autocomplete variants return LocationBase[].
#[tokio::test]
async fn autocomplete_variants() {
    let cases = [
        (SearchKind::Any, None, "/locations/v1/autocomplete"),
        (SearchKind::Any, Some("UY"), "/locations/v1/UY/autocomplete"),
        (
            SearchKind::Cities,
            None,
            "/locations/v1/cities/autocomplete",
        ),
        (
            SearchKind::Cities,
            Some("UY"),
            "/locations/v1/cities/UY/autocomplete",
        ),
        (SearchKind::Poi, None, "/locations/v1/poi/autocomplete"),
        (
            SearchKind::Poi,
            Some("UY"),
            "/locations/v1/poi/UY/autocomplete",
        ),
    ];
    for (kind, country, p) in cases {
        let (_s, c) = serve(get(p).and(query_param("q", "Mont")), "autocomplete.json").await;
        let found = c
            .locations()
            .autocomplete(kind, "Mont", country)
            .await
            .unwrap();
        assert_eq!(
            found[0].localized_name.as_deref(),
            Some("Montevideo"),
            "{p}"
        );
    }
}

// AC-P1-LOC-3: geoposition returns a list (generic) or a single object (cities, poi).
#[tokio::test]
async fn geoposition_variants() {
    let at: LatLon = "-34.9,-56.16".parse().unwrap();

    let (_s, c) = serve(
        get("/locations/v1/geoposition/search")
            .and(query_param("q", "-34.9,-56.16"))
            .and(query_param("topLevel", "true")),
        "locations.json",
    )
    .await;
    assert_eq!(
        c.locations()
            .geoposition(at, false, true)
            .await
            .unwrap()
            .len(),
        1
    );

    let (_s, c) = serve(
        get("/locations/v1/cities/geoposition/search"),
        "location.json",
    )
    .await;
    assert_eq!(
        c.locations()
            .city_by_geoposition(at, false, false)
            .await
            .unwrap()
            .key,
        "349269"
    );

    let (_s, c) = serve(get("/locations/v1/poi/geoposition/search"), "location.json").await;
    assert_eq!(
        c.locations()
            .poi_by_geoposition(at, false, false)
            .await
            .unwrap()
            .key,
        "349269"
    );
}

// AC-P1-LOC-3: out-of-range coordinates are rejected before any request.
#[test]
fn geoposition_rejects_bad_coordinates() {
    assert!(LatLon::new(-91.0, 0.0).is_err());
    assert!(LatLon::new(0.0, 180.5).is_err());
}

// AC-P1-LOC-4
#[tokio::test]
async fn ip_lookup_returns_one_location() {
    let (_s, c) = serve(
        get("/locations/v1/cities/ipaddress").and(query_param("q", "190.64.0.1")),
        "location.json",
    )
    .await;
    let loc = c.locations().by_ip("190.64.0.1", false).await.unwrap();
    assert_eq!(loc.localized_name.as_deref(), Some("Montevideo"));
}

// AC-P1-LOC-5
#[tokio::test]
async fn get_by_key_and_neighbors() {
    let (_s, c) = serve(get("/locations/v1/349269"), "location.json").await;
    let loc = c.locations().get("349269", false).await.unwrap();
    let tz = loc.time_zone.unwrap();
    assert_eq!(tz.gmt_offset, Some(-3.0));
    let elevation = loc.geo_position.unwrap().elevation.unwrap();
    assert_eq!(elevation.metric.value, Some(43.0));

    let (_s, c) = serve(
        get("/locations/v1/cities/neighbors/349269"),
        "locations.json",
    )
    .await;
    assert_eq!(
        c.locations()
            .neighbors("349269", false)
            .await
            .unwrap()
            .len(),
        1
    );
}

// AC-P1-LOC-6
#[tokio::test]
async fn city_translation_variants() {
    let cases = [
        (scope(None, None), "/locations/v1/cities/translate"),
        (scope(Some("UY"), None), "/locations/v1/cities/UY/translate"),
        (
            scope(Some("UY"), Some("MO")),
            "/locations/v1/cities/UY/MO/translate",
        ),
    ];
    for (s, p) in cases {
        let (_s, c) = serve(get(p).and(query_param("q", "Montevideo")), "locations.json").await;
        let found = c
            .locations()
            .translate("Montevideo", &s, &SearchOptions::default())
            .await
            .unwrap();
        assert_eq!(found.len(), 1, "{p}");
    }
}

// AC-P1-LOC-7
#[tokio::test]
async fn list_endpoints() {
    let (_s, c) = serve(get("/locations/v1/regions"), "areas.json").await;
    assert_eq!(
        c.locations().regions().await.unwrap()[0].id.as_deref(),
        Some("SAM")
    );

    let (_s, c) = serve(get("/locations/v1/countries"), "areas.json").await;
    assert_eq!(c.locations().countries(None).await.unwrap().len(), 2);

    let (_s, c) = serve(get("/locations/v1/countries/SAM"), "areas.json").await;
    assert_eq!(c.locations().countries(Some("SAM")).await.unwrap().len(), 2);

    let (_s, c) = serve(get("/locations/v1/countries/SAM/UY"), "area.json").await;
    assert_eq!(
        c.locations()
            .country("SAM", "UY")
            .await
            .unwrap()
            .localized_name
            .as_deref(),
        Some("Uruguay")
    );

    let (_s, c) = serve(get("/locations/v1/adminareas"), "adminareas.json").await;
    assert_eq!(
        c.locations().admin_areas(None, None).await.unwrap()[0].level,
        Some(1)
    );

    let (_s, c) = serve(
        get("/locations/v1/adminareas/UY").and(query_param("offset", "25")),
        "adminareas.json",
    )
    .await;
    let areas = c
        .locations()
        .admin_areas(Some("UY"), Some(25))
        .await
        .unwrap();
    assert_eq!(areas[0].country_id.as_deref(), Some("UY"));

    for count in TopCities::ALL {
        let p = format!("/locations/v1/topcities/{count}");
        let (_s, c) = serve(get(&p), "locations.json").await;
        assert_eq!(
            c.locations().top_cities(*count, false).await.unwrap().len(),
            1
        );
    }

    let (_s, c) = serve(get("/locations/v1/topcities/regions/SAM"), "locations.json").await;
    assert_eq!(
        c.locations()
            .top_cities_by_region("SAM", false)
            .await
            .unwrap()
            .len(),
        1
    );
}

// ---------------------------------------------------------------- Current conditions

// AC-P1-CUR-1
#[tokio::test]
async fn current_conditions_with_details_and_photos() {
    let (_s, c) = serve(
        get("/currentconditions/v1/349269")
            .and(query_param("details", "true"))
            .and(query_param("getPhotos", "true")),
        "current.json",
    )
    .await;
    let cur = c.current().get("349269", true, true).await.unwrap();
    assert_eq!(cur.weather_text.as_deref(), Some("Mostly sunny"));
    assert_eq!(cur.temperature.unwrap().metric.value, Some(23.1));
    assert_eq!(cur.uv_index, Some(8));
    // Current conditions report wind speed in both unit systems.
    assert!(matches!(
        cur.wind.unwrap().speed,
        Some(clima::models::Quantity::Both(_))
    ));
}

// AC-P1-CUR-2
#[tokio::test]
async fn historical_6h_and_24h() {
    let (_s, c) = serve(
        get("/currentconditions/v1/349269/historical"),
        "current.json",
    )
    .await;
    assert_eq!(
        c.current()
            .historical("349269", false, false)
            .await
            .unwrap()
            .len(),
        1
    );

    let (_s, c) = serve(
        get("/currentconditions/v1/349269/historical/24"),
        "current.json",
    )
    .await;
    assert_eq!(
        c.current()
            .historical("349269", true, false)
            .await
            .unwrap()
            .len(),
        1
    );
}

// AC-P1-CUR-3: only 50/100/150 exist; other values cannot be constructed.
#[tokio::test]
async fn current_top_cities() {
    for count in TopCities::ALL {
        let p = format!("/currentconditions/v1/topcities/{count}");
        let (_s, c) = serve(get(&p), "topcities_current.json").await;
        let list = c.current().top_cities(*count).await.unwrap();
        assert_eq!(list[0].key, "349269");
    }
    assert!("75".parse::<TopCities>().is_err());
}

// ---------------------------------------------------------------- Forecasts

// AC-P1-FC-1
#[tokio::test]
async fn daily_forecast_ranges() {
    for days in [Days::One, Days::Five, Days::Seven] {
        let p = format!("/forecasts/v1/daily/{days}day/349269");
        let (_s, c) = serve(get(&p), "daily_1day.json").await;
        let f = c.forecasts().daily("349269", days, false).await.unwrap();
        assert_eq!(f.daily_forecasts.len(), 1, "{p}");
    }
    assert_eq!(Days::ALL.len(), 5);
}

// AC-P1-FC-2
#[tokio::test]
async fn hourly_forecast_ranges() {
    for hours in [Hours::One, Hours::Twelve, Hours::TwentyFour] {
        let p = format!("/forecasts/v1/hourly/{hours}hour/349269");
        let (_s, c) = serve(get(&p), "hourly.json").await;
        let f = c.forecasts().hourly("349269", hours, false).await.unwrap();
        assert_eq!(f[0].icon_phrase.as_deref(), Some("Partly sunny"), "{p}");
        assert_eq!(f[0].temperature.as_ref().unwrap().value, Some(24.0));
    }
    assert_eq!(Hours::ALL.len(), 5);
}

// AC-P1-FC-3: metric and details are sent; the detailed model deserializes.
#[tokio::test]
async fn detailed_daily_forecast_model() {
    let server = MockServer::start().await;
    Mock::given(path("/forecasts/v1/daily/5day/349269"))
        .and(query_param("metric", "true"))
        .and(query_param("details", "true"))
        .respond_with(ok("daily_5day_details.json"))
        .expect(1)
        .mount(&server)
        .await;
    let c = AccuWeatherClient::builder()
        .api_key(TEST_KEY)
        .base_url(server.uri())
        .metric(true)
        .build()
        .unwrap();
    let f = c
        .forecasts()
        .daily("349269", Days::Five, true)
        .await
        .unwrap();
    let d = &f.daily_forecasts[0];
    assert_eq!(d.sun.as_ref().unwrap().epoch_rise, Some(1796028000));
    assert_eq!(
        d.moon.as_ref().unwrap().phase.as_deref(),
        Some("WaxingGibbous")
    );
    assert_eq!(
        d.real_feel_temperature
            .as_ref()
            .unwrap()
            .maximum
            .phrase
            .as_deref(),
        Some("Pleasant")
    );
    assert_eq!(
        d.air_and_pollen.as_ref().unwrap()[0].category_value,
        Some(4)
    );
    assert_eq!(d.day.precipitation_probability, Some(5));
    // Fields not modelled explicitly are kept, not dropped.
    assert!(d.day.extra.contains_key("Evapotranspiration"));
}

// ---------------------------------------------------------------- Translations, index metadata

// AC-P1-TR-1
#[tokio::test]
async fn translations_endpoints() {
    let (_s, c) = serve(get("/translations/v1/groups"), "translation_groups.json").await;
    assert_eq!(c.translations().groups().await.unwrap()[1].id, 2);

    let (_s, c) = serve(get("/translations/v1/groups/1"), "translations.json").await;
    assert_eq!(
        c.translations().group(1).await.unwrap()[0].text.as_deref(),
        Some("Soleado")
    );

    let (_s, c) = serve(get("/translations/v1/languages"), "languages.json").await;
    let langs = c.translations().languages().await.unwrap();
    assert_eq!(langs[0].id, 1);
    assert_eq!(langs[0].iso.as_deref(), Some("en-us"));
    assert_eq!(langs[0].microsoft_code.as_deref(), Some("en-us"));
}

// AC-P1-IDX-1
#[tokio::test]
async fn index_metadata_endpoints() {
    let (_s, c) = serve(get("/indices/v1/daily"), "index_meta.json").await;
    assert_eq!(c.indices().daily_metadata().await.unwrap()[0].id, 1);

    let (_s, c) = serve(get("/indices/v1/daily/1"), "index_meta_one.json").await;
    assert_eq!(c.indices().daily_index_metadata(1).await.unwrap().id, 1);

    let (_s, c) = serve(get("/indices/v1/daily/groups"), "index_groups.json").await;
    assert_eq!(
        c.indices().groups().await.unwrap()[0].name.as_deref(),
        Some("Sporting")
    );

    let (_s, c) = serve(get("/indices/v1/daily/groups/1"), "index_meta.json").await;
    assert_eq!(c.indices().group(1).await.unwrap().len(), 1);

    let (_s, c) = serve(get("/indices/v1/hourly"), "index_meta.json").await;
    assert_eq!(c.indices().hourly_metadata().await.unwrap().len(), 1);

    let (_s, c) = serve(get("/indices/v1/hourly/1"), "index_meta_one.json").await;
    assert_eq!(c.indices().hourly_index_metadata(1).await.unwrap().id, 1);
}

// Location indices (Phase 2, AC-P2-IDX-1/3) share the module; covered here once.
#[tokio::test]
async fn location_indices_decode() {
    let (_s, c) = serve(
        get("/indices/v1/daily/1day/349269/groups/1"),
        "indices.json",
    )
    .await;
    let list = c
        .indices()
        .for_location(
            "349269",
            IndexRange::Daily(IndexDays::One),
            IndexSelector::Group(1),
            false,
        )
        .await
        .unwrap();
    assert_eq!(list[0].value, Some(7.4));
    assert_eq!(list[0].category_value, Some(4));
}
