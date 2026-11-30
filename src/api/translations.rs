//! Translations API: `/translations/v1`.

use crate::cache::ttl;
use crate::client::{AccuWeatherClient, Request};
use crate::error::Result;
use crate::models::{Language, Translation, TranslationGroup};

pub struct Translations<'a> {
    pub(crate) client: &'a AccuWeatherClient,
}

impl Translations<'_> {
    /// `GET /translations/v1/groups`.
    pub async fn groups(&self) -> Result<Vec<TranslationGroup>> {
        self.client
            .get_json(Request::new("/translations/v1/groups", ttl::metadata()))
            .await
    }

    /// `GET /translations/v1/groups/{groupID}`.
    pub async fn group(&self, group_id: i32) -> Result<Vec<Translation>> {
        let req = Request::new(
            format!("/translations/v1/groups/{group_id}"),
            ttl::metadata(),
        );
        self.client.get_json(req).await
    }

    /// `GET /translations/v1/languages`.
    pub async fn languages(&self) -> Result<Vec<Language>> {
        self.client
            .get_json(Request::new("/translations/v1/languages", ttl::metadata()))
            .await
    }
}
