//! Current Conditions API: `/currentconditions/v1`.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{CurrentConditions, TopCityCurrentConditions};
use crate::params::TopCities;

pub struct Current<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Current<'_> {
    /// `GET /currentconditions/v1/{locationKey}`. The API returns a one-element array; this
    /// returns that element.
    pub async fn get(
        &self,
        location_key: &str,
        details: bool,
        photos: bool,
    ) -> Result<CurrentConditions> {
        let req = Request::new(
            format!("/currentconditions/v1/{location_key}"),
            ttl::current(),
        )
        .flag("details", details)
        .flag("getPhotos", photos);
        let mut list: Vec<CurrentConditions> = self.client.get_json(req).await?;
        if list.is_empty() {
            return Err(crate::Error::NotFound(Default::default()));
        }
        Ok(list.swap_remove(0))
    }

    /// `GET /currentconditions/v1/{locationKey}/historical` (past 6 hours), or
    /// `/historical/24` when `last_24h` is true.
    pub async fn historical(
        &self,
        location_key: &str,
        last_24h: bool,
        details: bool,
    ) -> Result<Vec<CurrentConditions>> {
        let suffix = if last_24h { "/24" } else { "" };
        let req = Request::new(
            format!("/currentconditions/v1/{location_key}/historical{suffix}"),
            ttl::current(),
        )
        .flag("details", details);
        self.client.get_json(req).await
    }

    /// `GET /currentconditions/v1/topcities/{50|100|150}`.
    pub async fn top_cities(&self, count: TopCities) -> Result<Vec<TopCityCurrentConditions>> {
        let req = Request::new(
            format!("/currentconditions/v1/topcities/{count}"),
            ttl::current(),
        );
        self.client.get_json(req).await
    }
}
