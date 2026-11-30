//! Forecasts API: `/forecasts/v1/daily` and `/forecasts/v1/hourly`.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{DailyForecastResponse, HourlyForecast};
use crate::params::{Days, Hours};

pub struct Forecasts<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Forecasts<'_> {
    pub fn daily_request(location_key: &str, days: Days, details: bool) -> Request {
        Request::new(
            format!("/forecasts/v1/daily/{days}day/{location_key}"),
            ttl::daily(),
        )
        .with_metric()
        .flag("details", details)
    }

    pub fn hourly_request(location_key: &str, hours: Hours, details: bool) -> Request {
        Request::new(
            format!("/forecasts/v1/hourly/{hours}hour/{location_key}"),
            ttl::hourly(),
        )
        .with_metric()
        .flag("details", details)
    }

    /// `GET /forecasts/v1/daily/{N}day/{locationKey}`. 10 and 15 days need a Prime or Elite plan.
    pub async fn daily(
        &self,
        location_key: &str,
        days: Days,
        details: bool,
    ) -> Result<DailyForecastResponse> {
        self.client
            .get_json(Self::daily_request(location_key, days, details))
            .await
    }

    /// `GET /forecasts/v1/hourly/{N}hour/{locationKey}`. 72 and 120 hours need a Prime or Elite
    /// plan.
    pub async fn hourly(
        &self,
        location_key: &str,
        hours: Hours,
        details: bool,
    ) -> Result<Vec<HourlyForecast>> {
        self.client
            .get_json(Self::hourly_request(location_key, hours, details))
            .await
    }
}
