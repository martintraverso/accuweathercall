//! Alerts API (`/alerts/v1`) and Imagery API (`/imagery/v1`). Both need the Prime plan or
//! higher.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{Alert, ImageryMaps};
use crate::params::MapSize;

pub struct Alerts<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Alerts<'_> {
    /// `GET /alerts/v1/{locationKey}`: active government-issued alerts. An alert's `disclaimer`
    /// must be shown with it.
    pub async fn for_location(&self, location_key: &str, details: bool) -> Result<Vec<Alert>> {
        let req = Request::new(format!("/alerts/v1/{location_key}"), ttl::alerts())
            .flag("details", details);
        self.client.get_json(req).await
    }
}

pub struct Imagery<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Imagery<'_> {
    /// `GET /imagery/v1/maps/radsat/{size}/{locationKey}`: radar and satellite image URLs.
    pub async fn maps(&self, location_key: &str, size: MapSize) -> Result<ImageryMaps> {
        let req = Request::new(
            format!("/imagery/v1/maps/radsat/{size}/{location_key}"),
            ttl::imagery(),
        );
        self.client.get_json(req).await
    }
}
