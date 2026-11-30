//! Live smoke tests against the real AccuWeather API (AC-P1-LIVE-1).
//!
//! Ignored by default. Run with a key:
//!
//! ```sh
//! ACCUWEATHER_API_KEY=... cargo test --test live -- --ignored --test-threads=1
//! ```
//!
//! Set `ACCUWEATHER_AUTH_SCHEME=raw` to send the bare key instead of `Bearer <key>`.
//! Each run costs about 3 API calls.

use clima::api::locations::{Scope, SearchKind, SearchOptions};
use clima::params::Days;
use clima::{AccuWeatherClient, AuthScheme};

fn live_client() -> AccuWeatherClient {
    let key =
        std::env::var("ACCUWEATHER_API_KEY").expect("set ACCUWEATHER_API_KEY to run live tests");
    let scheme = match std::env::var("ACCUWEATHER_AUTH_SCHEME").as_deref() {
        Ok("raw") => AuthScheme::Raw,
        _ => AuthScheme::Bearer,
    };
    AccuWeatherClient::builder()
        .api_key(key)
        .auth_scheme(scheme)
        .metric(true)
        .build()
        .expect("client builds")
}

async fn montevideo_key(c: &AccuWeatherClient) -> String {
    let scope = Scope {
        country_code: Some("UY".into()),
        admin_code: None,
    };
    let found = c
        .locations()
        .search(
            SearchKind::Cities,
            "Montevideo",
            &scope,
            &SearchOptions::default(),
        )
        .await
        .expect("location search works");
    found.first().expect("Montevideo is found").key.clone()
}

#[tokio::test]
#[ignore = "calls the live API; needs ACCUWEATHER_API_KEY"]
async fn live_search_current_and_daily() {
    let c = live_client();
    let key = montevideo_key(&c).await;

    let current = c
        .current()
        .get(&key, false, false)
        .await
        .expect("current conditions");
    assert!(current.weather_text.is_some());

    let daily = c
        .forecasts()
        .daily(&key, Days::One, false)
        .await
        .expect("1-day forecast");
    assert_eq!(daily.daily_forecasts.len(), 1);
    println!(
        "{key}: {} / {}",
        current.weather_text.unwrap_or_default(),
        daily.headline.text
    );
}
