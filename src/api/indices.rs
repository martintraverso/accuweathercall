//! Indices API: `/indices/v1`.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{Index, IndexGroup, IndexInfo};
use crate::params::{IndexDays, IndexHours};

/// Which indices to return for a location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexSelector {
    All,
    Group(i32),
    Index(i32),
}

/// The forecast range of a location index request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexRange {
    Daily(IndexDays),
    Hourly(IndexHours),
}

pub struct Indices<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Indices<'_> {
    pub fn location_request(
        location_key: &str,
        range: IndexRange,
        selector: IndexSelector,
        details: bool,
    ) -> Request {
        let base = match range {
            IndexRange::Daily(d) => format!("/indices/v1/daily/{d}day/{location_key}"),
            IndexRange::Hourly(h) => format!("/indices/v1/hourly/{h}hour/{location_key}"),
        };
        let path = match selector {
            IndexSelector::All => base,
            IndexSelector::Group(g) => format!("{base}/groups/{g}"),
            IndexSelector::Index(i) => format!("{base}/{i}"),
        };
        Request::new(path, ttl::indices()).flag("details", details)
    }

    /// Index values for a location: all, one group, or one index, daily or hourly.
    pub async fn for_location(
        &self,
        location_key: &str,
        range: IndexRange,
        selector: IndexSelector,
        details: bool,
    ) -> Result<Vec<Index>> {
        self.client
            .get_json(Self::location_request(
                location_key,
                range,
                selector,
                details,
            ))
            .await
    }

    /// `GET /indices/v1/daily`: metadata for every daily index.
    pub async fn daily_metadata(&self) -> Result<Vec<IndexInfo>> {
        self.client
            .get_json(Request::new("/indices/v1/daily", ttl::metadata()))
            .await
    }

    /// `GET /indices/v1/daily/{indexID}`.
    pub async fn daily_index_metadata(&self, index_id: i32) -> Result<IndexInfo> {
        self.client
            .get_json(Request::new(
                format!("/indices/v1/daily/{index_id}"),
                ttl::metadata(),
            ))
            .await
    }

    /// `GET /indices/v1/daily/groups`.
    pub async fn groups(&self) -> Result<Vec<IndexGroup>> {
        self.client
            .get_json(Request::new("/indices/v1/daily/groups", ttl::metadata()))
            .await
    }

    /// `GET /indices/v1/daily/groups/{groupID}`: the indices in a group.
    pub async fn group(&self, group_id: i32) -> Result<Vec<IndexInfo>> {
        self.client
            .get_json(Request::new(
                format!("/indices/v1/daily/groups/{group_id}"),
                ttl::metadata(),
            ))
            .await
    }

    /// `GET /indices/v1/hourly`.
    pub async fn hourly_metadata(&self) -> Result<Vec<IndexInfo>> {
        self.client
            .get_json(Request::new("/indices/v1/hourly", ttl::metadata()))
            .await
    }

    /// `GET /indices/v1/hourly/{indexID}`.
    pub async fn hourly_index_metadata(&self, index_id: i32) -> Result<IndexInfo> {
        self.client
            .get_json(Request::new(
                format!("/indices/v1/hourly/{index_id}"),
                ttl::metadata(),
            ))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn location_paths() {
        let p = |r, s| {
            Indices::location_request("1", r, s, false)
                .path()
                .to_owned()
        };
        assert_eq!(
            p(IndexRange::Daily(IndexDays::Five), IndexSelector::All),
            "/indices/v1/daily/5day/1"
        );
        assert_eq!(
            p(IndexRange::Daily(IndexDays::One), IndexSelector::Group(2)),
            "/indices/v1/daily/1day/1/groups/2"
        );
        assert_eq!(
            p(
                IndexRange::Hourly(IndexHours::Twelve),
                IndexSelector::Index(29)
            ),
            "/indices/v1/hourly/12hour/1/29"
        );
    }
}
