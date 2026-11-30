//! MinuteCast API: `/forecasts/v1/minute`. Billed separately from Core Weather (free tier:
//! 50 calls a day).

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{DbzColor, MinuteForecast, SimpleDbzColor};
use crate::params::LatLon;

/// MinuteCast's own default language, which differs from the rest of the API (`en-us`).
pub const MINUTECAST_DEFAULT_LANGUAGE: &str = "en";

pub struct MinuteCast<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl MinuteCast<'_> {
    pub fn forecast_request(at: LatLon, language: &str, details: bool) -> Request {
        Request::new("/forecasts/v1/minute", ttl::minutecast())
            .param("q", at)
            .param("language", language)
            .flag("details", details)
    }

    /// `GET /forecasts/v1/minute?q=lat,lon`: precipitation for the next 120 minutes. Uses the
    /// client's language if one was set, otherwise `en`.
    pub async fn forecast(&self, at: LatLon, details: bool) -> Result<MinuteForecast> {
        let language = self
            .client
            .explicit_language()
            .unwrap_or(MINUTECAST_DEFAULT_LANGUAGE);
        self.client
            .get_json(Self::forecast_request(at, language, details))
            .await
    }

    /// `GET /forecasts/v1/minute/colors`.
    pub async fn colors(&self) -> Result<Vec<DbzColor>> {
        let req = Request::new("/forecasts/v1/minute/colors", ttl::metadata()).without_language();
        self.client.get_json(req).await
    }

    /// `GET /forecasts/v1/minute/colors/simple`.
    pub async fn simple_colors(&self) -> Result<Vec<SimpleDbzColor>> {
        let req =
            Request::new("/forecasts/v1/minute/colors/simple", ttl::metadata()).without_language();
        self.client.get_json(req).await
    }
}
