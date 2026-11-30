//! Tropical API: `/tropical/v1/gov/storms`. Needs the Prime plan or higher.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{Storm, StormForecast, StormPosition, StormStatus};
use crate::params::Basin;

const BASE: &str = "/tropical/v1/gov/storms";

/// Identifies one storm: year, basin, and government ID (depression number).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StormId {
    pub year: i32,
    pub basin: Basin,
    pub gov_id: i32,
}

impl StormId {
    fn path(&self) -> String {
        format!("{BASE}/{}/{}/{}", self.year, self.basin, self.gov_id)
    }
}

/// Options for the positions endpoints.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PositionOptions {
    pub details: bool,
    /// API default: true.
    pub include_landmarks: bool,
    pub radii_geometry: bool,
}

impl Default for PositionOptions {
    fn default() -> Self {
        Self {
            details: false,
            include_landmarks: true,
            radii_geometry: false,
        }
    }
}

/// Options for the forecasts endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ForecastOptions {
    pub details: bool,
    pub window_geometry: bool,
    pub radii_geometry: bool,
}

pub struct Tropical<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Tropical<'_> {
    pub fn active_path(basin: Option<Basin>) -> String {
        match basin {
            Some(b) => format!("{BASE}/active/{b}"),
            None => format!("{BASE}/active"),
        }
    }

    /// `GET .../active` or `.../active/{basin}`.
    pub async fn active(&self, basin: Option<Basin>) -> Result<Vec<Storm>> {
        let req = Request::new(Self::active_path(basin), ttl::tropical()).without_language();
        self.client.get_json(req).await
    }

    /// `GET .../active/{basin}/{govId}`.
    pub async fn active_storm(&self, basin: Basin, gov_id: i32) -> Result<Storm> {
        let req = Request::new(format!("{BASE}/active/{basin}/{gov_id}"), ttl::tropical())
            .without_language();
        self.client.get_json(req).await
    }

    /// `GET .../{year}` or `.../{year}/{basin}`.
    pub async fn storms(
        &self,
        year: i32,
        basin: Option<Basin>,
        details: bool,
    ) -> Result<Vec<Storm>> {
        let path = match basin {
            Some(b) => format!("{BASE}/{year}/{b}"),
            None => format!("{BASE}/{year}"),
        };
        let req = Request::new(path, ttl::tropical()).flag("details", details);
        self.client.get_json(req).await
    }

    /// `GET .../{year}/{basin}/{govId}`.
    pub async fn storm(&self, id: StormId, details: bool) -> Result<Storm> {
        let req = Request::new(id.path(), ttl::tropical()).flag("details", details);
        self.client.get_json(req).await
    }

    /// `GET .../statuses` or `.../statuses/{basin}`.
    pub async fn statuses(&self, basin: Option<Basin>, details: bool) -> Result<Vec<StormStatus>> {
        let path = match basin {
            Some(b) => format!("{BASE}/statuses/{b}"),
            None => format!("{BASE}/statuses"),
        };
        let req = Request::new(path, ttl::metadata())
            .without_language()
            .flag("details", details);
        self.client.get_json(req).await
    }

    fn positions_request(id: StormId, current: bool, opts: PositionOptions) -> Request {
        let suffix = if current {
            "/positions/current"
        } else {
            "/positions"
        };
        Request::new(format!("{}{suffix}", id.path()), ttl::tropical())
            .flag("details", opts.details)
            .param("includeLandmarks", opts.include_landmarks)
            .flag("radiiGeometry", opts.radii_geometry)
    }

    /// `GET .../{year}/{basin}/{govId}/positions`.
    pub async fn positions(
        &self,
        id: StormId,
        opts: PositionOptions,
    ) -> Result<Vec<StormPosition>> {
        self.client
            .get_json(Self::positions_request(id, false, opts))
            .await
    }

    /// `GET .../{year}/{basin}/{govId}/positions/current`.
    pub async fn current_position(
        &self,
        id: StormId,
        opts: PositionOptions,
    ) -> Result<StormPosition> {
        self.client
            .get_json(Self::positions_request(id, true, opts))
            .await
    }

    /// `GET .../{year}/{basin}/{govId}/forecasts`.
    pub async fn forecasts(
        &self,
        id: StormId,
        opts: ForecastOptions,
    ) -> Result<Vec<StormForecast>> {
        let req = Request::new(format!("{}/forecasts", id.path()), ttl::tropical())
            .flag("details", opts.details)
            .flag("windowGeometry", opts.window_geometry)
            .flag("radiiGeometry", opts.radii_geometry);
        self.client.get_json(req).await
    }
}
