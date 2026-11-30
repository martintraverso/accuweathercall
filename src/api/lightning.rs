//! Lightning API: `/lightning/v1`. Billed separately (free tier: 50 calls a day); most
//! endpoints are Enterprise-only.

use chrono::DateTime;

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::{Error, Result};
use crate::models::{HistoricalLightning, LightningForecast, StrikeCollection};
use crate::params::{LatLon, LightningInterval, StrikeType};

/// Strikes per page for the paged endpoints.
pub const PAGE_SIZE: i64 = 5000;
/// Maximum search radius in miles.
pub const MAX_RADIUS_MILES: u32 = 60;
/// Safety stop for `historical_all`.
pub const MAX_PAGES: u32 = 200;

/// Lightning forecasts cover North America only.
pub fn check_forecast_coverage(at: LatLon) -> Result<()> {
    if (20.0..=55.0).contains(&at.lat) && (-130.0..=-60.0).contains(&at.lon) {
        Ok(())
    } else {
        Err(Error::InvalidInput(format!(
            "{at} is outside lightning forecast coverage (latitude 20 to 55, longitude -130 to -60)"
        )))
    }
}

fn check_radius(miles: u32) -> Result<()> {
    if (1..=MAX_RADIUS_MILES).contains(&miles) {
        Ok(())
    } else {
        Err(Error::InvalidInput(format!(
            "distance radius {miles} must be between 1 and {MAX_RADIUS_MILES} miles"
        )))
    }
}

/// A box given by its north-west and south-east corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoundingBox {
    pub upper_left: LatLon,
    pub lower_right: LatLon,
}

impl BoundingBox {
    pub fn new(upper_left: LatLon, lower_right: LatLon) -> Result<Self> {
        if upper_left.lat <= lower_right.lat || upper_left.lon >= lower_right.lon {
            return Err(Error::InvalidInput(format!(
                "upper-left {upper_left} must be north-west of lower-right {lower_right}"
            )));
        }
        Ok(Self {
            upper_left,
            lower_right,
        })
    }
}

/// A historical lightning query: one 24-hour period from `start_date`, within a radius.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoricalQuery {
    pub at: LatLon,
    /// ISO 8601 date-time with offset, e.g. `2024-08-25T00:00:00+00:00`.
    pub start_date: String,
    pub distance_radius: u32,
    pub strike_type: Option<StrikeType>,
    pub details: bool,
}

impl HistoricalQuery {
    fn validate(&self) -> Result<()> {
        check_radius(self.distance_radius)?;
        DateTime::parse_from_rfc3339(&self.start_date).map_err(|_| {
            Error::InvalidInput(format!(
                "start date '{}' must be ISO 8601 with an offset, e.g. 2024-08-25T00:00:00+00:00",
                self.start_date
            ))
        })?;
        Ok(())
    }
}

pub struct Lightning<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Lightning<'_> {
    /// `GET /lightning/v1/forecasts/geoposition?q=lat,lon`. Rejects points outside coverage
    /// before any request.
    pub async fn forecast(&self, at: LatLon) -> Result<LightningForecast> {
        check_forecast_coverage(at)?;
        let req = Request::new("/lightning/v1/forecasts/geoposition", ttl::lightning())
            .without_language()
            .param("q", at);
        self.client.get_json(req).await
    }

    /// `GET /lightning/v1/{N}min/geoposition/radius.geojson`: recent strikes within a radius
    /// (1-60 miles).
    pub async fn recent(
        &self,
        at: LatLon,
        interval: LightningInterval,
        distance_radius: u32,
    ) -> Result<StrikeCollection> {
        check_radius(distance_radius)?;
        let req = Request::new(
            format!("/lightning/v1/{interval}min/geoposition/radius.geojson"),
            ttl::lightning(),
        )
        .without_language()
        .param("q", at)
        .param("distanceRadius", distance_radius);
        self.client.get_json(req).await
    }

    /// `GET /lightning/v1/{N}min/geoposition/points.geojson`: recent strikes in a box. `page`
    /// selects a set of 5000 strikes (0 is the first).
    pub async fn bounding_box(
        &self,
        bbox: BoundingBox,
        interval: LightningInterval,
        page: Option<u32>,
    ) -> Result<StrikeCollection> {
        let req = Request::new(
            format!("/lightning/v1/{interval}min/geoposition/points.geojson"),
            ttl::lightning(),
        )
        .without_language()
        .param("upperLeft", bbox.upper_left)
        .param("lowerRight", bbox.lower_right)
        .opt_param("offset", page);
        self.client.get_json(req).await
    }

    /// `GET /lightning/v1/historical/geoposition/radius`: one page (`page` 0 = first 5000
    /// strikes) of a historical query.
    pub async fn historical(
        &self,
        query: &HistoricalQuery,
        page: u32,
    ) -> Result<HistoricalLightning> {
        query.validate()?;
        let req = Request::new(
            "/lightning/v1/historical/geoposition/radius",
            ttl::lightning(),
        )
        .without_language()
        .param("q", query.at)
        .param("startDate", &query.start_date)
        .param("distanceRadius", query.distance_radius)
        .param("offset", page)
        .opt_param("strikeType", query.strike_type)
        .flag("details", query.details);
        self.client.get_json(req).await
    }

    /// Every page of a historical query. Stops when `totalCount` strikes have been fetched, a
    /// page is empty, or after [`MAX_PAGES`] pages.
    pub async fn historical_all(
        &self,
        query: &HistoricalQuery,
    ) -> Result<Vec<HistoricalLightning>> {
        let mut pages = Vec::new();
        let mut fetched: i64 = 0;
        for page in 0..MAX_PAGES {
            let result = self.historical(query, page).await?;
            let count = result.results_count.unwrap_or_else(|| {
                result
                    .lightning_strikes
                    .as_ref()
                    .map_or(0, |s| s.features.len() as i64)
            });
            let total = result.total_count.unwrap_or(0);
            pages.push(result);
            fetched += count;
            if count == 0 || fetched >= total {
                break;
            }
        }
        Ok(pages)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ll(lat: f64, lon: f64) -> LatLon {
        LatLon::new(lat, lon).unwrap()
    }

    #[test]
    fn coverage() {
        assert!(check_forecast_coverage(ll(40.0, -100.0)).is_ok());
        assert!(check_forecast_coverage(ll(-34.9, -56.1)).is_err());
        assert!(check_forecast_coverage(ll(40.0, -59.0)).is_err());
    }

    #[test]
    fn radius_and_box() {
        assert!(check_radius(0).is_err());
        assert!(check_radius(61).is_err());
        assert!(check_radius(60).is_ok());
        assert!(BoundingBox::new(ll(41.0, -81.0), ll(40.0, -80.0)).is_ok());
        assert!(BoundingBox::new(ll(40.0, -81.0), ll(41.0, -80.0)).is_err());
        assert!(BoundingBox::new(ll(41.0, -80.0), ll(40.0, -81.0)).is_err());
    }
}
