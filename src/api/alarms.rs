//! Alarms API: `/alarms/v1`.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::DailyAlarm;
use crate::params::AlarmDays;

pub struct Alarms<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Alarms<'_> {
    /// `GET /alarms/v1/{N}day/{locationKey}`. Days with no alarm have an empty `alarms` list.
    pub async fn daily(&self, location_key: &str, days: AlarmDays) -> Result<Vec<DailyAlarm>> {
        let req = Request::new(
            format!("/alarms/v1/{days}day/{location_key}"),
            ttl::alarms(),
        );
        self.client.get_json(req).await
    }
}
