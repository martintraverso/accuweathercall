//! Indices API: `/indices/v1`.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::{Error, Result};
use crate::models::{Index, IndexGroup, IndexInfo};
use crate::params::{IndexDays, IndexHours};

/// Which indices to return for a location.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexSelector {
    All,
    /// One index group (`/groups/{id}`). Daily only: hourly indices have no group path.
    Group(i32),
    /// One index (`/{id}`).
    Index(i32),
    /// All indices, grouped by related indices (`groups=true`). Hourly only.
    Grouped,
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
    ) -> Result<Request> {
        let base = match range {
            IndexRange::Daily(d) => format!("/indices/v1/daily/{d}day/{location_key}"),
            IndexRange::Hourly(h) => format!("/indices/v1/hourly/{h}hour/{location_key}"),
        };
        let hourly = matches!(range, IndexRange::Hourly(_));
        let (path, grouped) =
            match selector {
                IndexSelector::All => (base, false),
                IndexSelector::Index(i) => (format!("{base}/{i}"), false),
                IndexSelector::Group(g) if !hourly => (format!("{base}/groups/{g}"), false),
                IndexSelector::Group(_) => return Err(Error::InvalidInput(
                    "hourly indices cannot be filtered by group ID; use the grouped option instead"
                        .to_owned(),
                )),
                IndexSelector::Grouped if hourly => (base, true),
                IndexSelector::Grouped => {
                    return Err(Error::InvalidInput(
                        "the grouped option exists only for hourly indices".to_owned(),
                    ))
                }
            };
        Ok(Request::new(path, ttl::indices())
            .flag("details", details)
            .flag("groups", grouped))
    }

    /// Index values for a location: all, one group, or one index, daily or hourly. Invalid
    /// combinations (a group ID for hourly, `Grouped` for daily) fail before any request.
    pub async fn for_location(
        &self,
        location_key: &str,
        range: IndexRange,
        selector: IndexSelector,
        details: bool,
    ) -> Result<Vec<Index>> {
        let req = Self::location_request(location_key, range, selector, details)?;
        self.client.get_json(req).await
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
                .unwrap()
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
        assert_eq!(
            p(
                IndexRange::Hourly(IndexHours::Twelve),
                IndexSelector::Grouped
            ),
            "/indices/v1/hourly/12hour/1"
        );
    }

    #[test]
    fn invalid_combinations_are_rejected() {
        let hourly = IndexRange::Hourly(IndexHours::One);
        let daily = IndexRange::Daily(IndexDays::One);
        assert!(Indices::location_request("1", hourly, IndexSelector::Group(1), false).is_err());
        assert!(Indices::location_request("1", daily, IndexSelector::Grouped, false).is_err());
    }
}
