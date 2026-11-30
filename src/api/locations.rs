//! Locations API: `/locations/v1`.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{AdministrativeArea, Area, Location, LocationBase};
use crate::params::{LatLon, TopCities};

/// What kind of location a text search or autocomplete looks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum SearchKind {
    /// Any location (city, postal code, or point of interest).
    #[default]
    Any,
    Cities,
    PostalCodes,
    Poi,
}

/// Country and admin-area scope for a search. `admin_code` without `country_code` is sent as a
/// query parameter.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scope {
    pub country_code: Option<String>,
    pub admin_code: Option<String>,
}

/// Optional parameters shared by text search endpoints.
#[derive(Debug, Clone, Default)]
pub struct SearchOptions {
    pub details: bool,
    /// Paging offset, in sets of 25.
    pub offset: Option<i32>,
    /// 0 = Always, 1 = Never, 2 = No official match (API default).
    pub alias: Option<u8>,
    /// POI type filter (POI searches only).
    pub poi_type: Option<String>,
}

/// Which geoposition search endpoint to call.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum GeoKind {
    /// `/geoposition/search`, returns a list.
    #[default]
    Any,
    /// `/cities/geoposition/search`, returns one location.
    Cities,
    /// `/poi/geoposition/search`, returns one location.
    Poi,
}

pub struct Locations<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

fn prefix(kind: SearchKind) -> &'static str {
    match kind {
        SearchKind::Any => "",
        SearchKind::Cities => "/cities",
        SearchKind::PostalCodes => "/postalcodes",
        SearchKind::Poi => "/poi",
    }
}

/// Builds the path and extra query parameters for a scoped endpoint ending in `suffix`.
fn scoped_path(
    kind: SearchKind,
    scope: &Scope,
    suffix: &str,
) -> (String, Vec<(&'static str, String)>) {
    let mut extra = Vec::new();
    let mut path = format!("/locations/v1{}", prefix(kind));
    match (&scope.country_code, &scope.admin_code) {
        // Postal code search has no {country}/{admin} path form.
        (Some(c), Some(a)) if kind != SearchKind::PostalCodes => {
            path.push_str(&format!("/{c}/{a}"))
        }
        (Some(c), admin) => {
            path.push_str(&format!("/{c}"));
            if let Some(a) = admin {
                extra.push(("adminCode", a.clone()));
            }
        }
        (None, admin) => {
            if let Some(a) = admin {
                extra.push(("adminCode", a.clone()));
            }
        }
    }
    path.push_str(suffix);
    (path, extra)
}

impl Locations<'_> {
    pub fn search_request(
        kind: SearchKind,
        query: &str,
        scope: &Scope,
        opts: &SearchOptions,
    ) -> Request {
        let (path, extra) = scoped_path(kind, scope, "/search");
        let mut req = Request::new(path, ttl::locations()).param("q", query);
        for (k, v) in extra {
            req = req.param(k, v);
        }
        req.flag("details", opts.details)
            .opt_param("offset", opts.offset)
            .opt_param("alias", opts.alias)
            .opt_param("type", opts.poi_type.as_deref())
    }

    /// Text search. Covers the 10 documented variants: generic, cities, postal codes, and POI,
    /// each optionally scoped by country and admin area.
    pub async fn search(
        &self,
        kind: SearchKind,
        query: &str,
        scope: &Scope,
        opts: &SearchOptions,
    ) -> Result<Vec<Location>> {
        self.client
            .get_json(Self::search_request(kind, query, scope, opts))
            .await
    }

    pub fn autocomplete_request(
        kind: SearchKind,
        query: &str,
        country_code: Option<&str>,
    ) -> Request {
        let kind = if kind == SearchKind::PostalCodes {
            SearchKind::Any
        } else {
            kind
        };
        let mut path = format!("/locations/v1{}", prefix(kind));
        if let Some(c) = country_code {
            path.push_str(&format!("/{c}"));
        }
        path.push_str("/autocomplete");
        Request::new(path, ttl::locations()).param("q", query)
    }

    /// Autocomplete (top 10 matches). `PostalCodes` falls back to the generic endpoint.
    pub async fn autocomplete(
        &self,
        kind: SearchKind,
        query: &str,
        country_code: Option<&str>,
    ) -> Result<Vec<LocationBase>> {
        self.client
            .get_json(Self::autocomplete_request(kind, query, country_code))
            .await
    }

    pub fn geoposition_request(
        kind: GeoKind,
        at: LatLon,
        details: bool,
        top_level: bool,
    ) -> Request {
        let path = match kind {
            GeoKind::Any => "/locations/v1/geoposition/search",
            GeoKind::Cities => "/locations/v1/cities/geoposition/search",
            GeoKind::Poi => "/locations/v1/poi/geoposition/search",
        };
        Request::new(path, ttl::locations())
            .param("q", at)
            .flag("details", details)
            .flag("topLevel", top_level)
    }

    /// `/geoposition/search`: every location at a point.
    pub async fn geoposition(
        &self,
        at: LatLon,
        details: bool,
        top_level: bool,
    ) -> Result<Vec<Location>> {
        self.client
            .get_json(Self::geoposition_request(
                GeoKind::Any,
                at,
                details,
                top_level,
            ))
            .await
    }

    /// `/cities/geoposition/search`: the city at a point.
    pub async fn city_by_geoposition(
        &self,
        at: LatLon,
        details: bool,
        top_level: bool,
    ) -> Result<Location> {
        self.client
            .get_json(Self::geoposition_request(
                GeoKind::Cities,
                at,
                details,
                top_level,
            ))
            .await
    }

    /// `/poi/geoposition/search`: the point of interest at a point.
    pub async fn poi_by_geoposition(
        &self,
        at: LatLon,
        details: bool,
        top_level: bool,
    ) -> Result<Location> {
        self.client
            .get_json(Self::geoposition_request(
                GeoKind::Poi,
                at,
                details,
                top_level,
            ))
            .await
    }

    /// `/cities/ipaddress?q=<ip>`.
    pub async fn by_ip(&self, ip: &str, details: bool) -> Result<Location> {
        let req = Request::new("/locations/v1/cities/ipaddress", ttl::locations())
            .param("q", ip)
            .flag("details", details);
        self.client.get_json(req).await
    }

    /// `/locations/v1/{locationKey}`.
    pub async fn get(&self, location_key: &str, details: bool) -> Result<Location> {
        let req = Request::new(format!("/locations/v1/{location_key}"), ttl::locations())
            .flag("details", details);
        self.client.get_json(req).await
    }

    /// `/locations/v1/cities/neighbors/{locationKey}`.
    pub async fn neighbors(&self, location_key: &str, details: bool) -> Result<Vec<Location>> {
        let req = Request::new(
            format!("/locations/v1/cities/neighbors/{location_key}"),
            ttl::locations(),
        )
        .flag("details", details);
        self.client.get_json(req).await
    }

    pub fn translate_request(query: &str, scope: &Scope, opts: &SearchOptions) -> Request {
        let (path, extra) = scoped_path(SearchKind::Cities, scope, "/translate");
        let mut req = Request::new(path, ttl::locations()).param("q", query);
        for (k, v) in extra {
            req = req.param(k, v);
        }
        req.flag("details", opts.details)
            .opt_param("offset", opts.offset)
            .opt_param("alias", opts.alias)
    }

    /// City translation: `/cities/translate`, `/cities/{country}/translate`,
    /// `/cities/{country}/{admin}/translate`.
    pub async fn translate(
        &self,
        query: &str,
        scope: &Scope,
        opts: &SearchOptions,
    ) -> Result<Vec<Location>> {
        self.client
            .get_json(Self::translate_request(query, scope, opts))
            .await
    }

    /// `/regions`.
    pub async fn regions(&self) -> Result<Vec<Area>> {
        self.client
            .get_json(Request::new("/locations/v1/regions", ttl::metadata()))
            .await
    }

    /// `/countries` or `/countries/{regionCode}`.
    pub async fn countries(&self, region_code: Option<&str>) -> Result<Vec<Area>> {
        let path = match region_code {
            Some(r) => format!("/locations/v1/countries/{r}"),
            None => "/locations/v1/countries".to_owned(),
        };
        self.client
            .get_json(Request::new(path, ttl::metadata()))
            .await
    }

    /// `/countries/{regionCode}/{countryCode}`.
    pub async fn country(&self, region_code: &str, country_code: &str) -> Result<Area> {
        let path = format!("/locations/v1/countries/{region_code}/{country_code}");
        self.client
            .get_json(Request::new(path, ttl::metadata()))
            .await
    }

    /// `/adminareas` or `/adminareas/{countryCode}`.
    pub async fn admin_areas(
        &self,
        country_code: Option<&str>,
        offset: Option<i32>,
    ) -> Result<Vec<AdministrativeArea>> {
        let path = match country_code {
            Some(c) => format!("/locations/v1/adminareas/{c}"),
            None => "/locations/v1/adminareas".to_owned(),
        };
        self.client
            .get_json(Request::new(path, ttl::metadata()).opt_param("offset", offset))
            .await
    }

    /// `/topcities/{50|100|150}`.
    pub async fn top_cities(&self, count: TopCities, details: bool) -> Result<Vec<Location>> {
        let req = Request::new(format!("/locations/v1/topcities/{count}"), ttl::metadata())
            .flag("details", details);
        self.client.get_json(req).await
    }

    /// `/topcities/regions/{regionCode}`.
    pub async fn top_cities_by_region(
        &self,
        region_code: &str,
        details: bool,
    ) -> Result<Vec<Location>> {
        let req = Request::new(
            format!("/locations/v1/topcities/regions/{region_code}"),
            ttl::metadata(),
        )
        .flag("details", details);
        self.client.get_json(req).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scope(c: Option<&str>, a: Option<&str>) -> Scope {
        Scope {
            country_code: c.map(Into::into),
            admin_code: a.map(Into::into),
        }
    }

    #[test]
    fn all_text_search_paths() {
        let o = SearchOptions::default();
        let cases = [
            (SearchKind::Any, scope(None, None), "/locations/v1/search"),
            (
                SearchKind::Any,
                scope(Some("UY"), None),
                "/locations/v1/UY/search",
            ),
            (
                SearchKind::Any,
                scope(Some("UY"), Some("MO")),
                "/locations/v1/UY/MO/search",
            ),
            (
                SearchKind::Cities,
                scope(None, None),
                "/locations/v1/cities/search",
            ),
            (
                SearchKind::Cities,
                scope(Some("UY"), None),
                "/locations/v1/cities/UY/search",
            ),
            (
                SearchKind::Cities,
                scope(Some("UY"), Some("MO")),
                "/locations/v1/cities/UY/MO/search",
            ),
            (
                SearchKind::PostalCodes,
                scope(None, None),
                "/locations/v1/postalcodes/search",
            ),
            (
                SearchKind::PostalCodes,
                scope(Some("US"), None),
                "/locations/v1/postalcodes/US/search",
            ),
            (
                SearchKind::Poi,
                scope(Some("US"), None),
                "/locations/v1/poi/US/search",
            ),
            (
                SearchKind::Poi,
                scope(Some("US"), Some("NY")),
                "/locations/v1/poi/US/NY/search",
            ),
        ];
        for (kind, s, expected) in cases {
            assert_eq!(
                Locations::search_request(kind, "x", &s, &o).path(),
                expected
            );
        }
    }

    #[test]
    fn all_autocomplete_paths() {
        let cases = [
            (SearchKind::Any, None, "/locations/v1/autocomplete"),
            (SearchKind::Any, Some("UY"), "/locations/v1/UY/autocomplete"),
            (
                SearchKind::Cities,
                None,
                "/locations/v1/cities/autocomplete",
            ),
            (
                SearchKind::Cities,
                Some("UY"),
                "/locations/v1/cities/UY/autocomplete",
            ),
            (SearchKind::Poi, None, "/locations/v1/poi/autocomplete"),
            (
                SearchKind::Poi,
                Some("UY"),
                "/locations/v1/poi/UY/autocomplete",
            ),
        ];
        for (kind, c, expected) in cases {
            assert_eq!(
                Locations::autocomplete_request(kind, "x", c).path(),
                expected
            );
        }
    }

    #[test]
    fn translate_paths() {
        let o = SearchOptions::default();
        assert_eq!(
            Locations::translate_request("x", &scope(None, None), &o).path(),
            "/locations/v1/cities/translate"
        );
        assert_eq!(
            Locations::translate_request("x", &scope(Some("UY"), None), &o).path(),
            "/locations/v1/cities/UY/translate"
        );
        assert_eq!(
            Locations::translate_request("x", &scope(Some("UY"), Some("MO")), &o).path(),
            "/locations/v1/cities/UY/MO/translate"
        );
    }
}
