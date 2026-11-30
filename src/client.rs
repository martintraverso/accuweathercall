//! HTTP client for the AccuWeather API.

use chrono::{Duration, Utc};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, EXPIRES};
use serde::de::DeserializeOwned;

use crate::cache::Cache;
use crate::error::{Error, Result};

pub const DEFAULT_BASE_URL: &str = "https://dataservice.accuweather.com";
pub const DEFAULT_LANGUAGE: &str = "en-us";

/// How the API key is placed in the `Authorization` header.
///
/// The Authentication page documents `Bearer <key>`. The cURL examples on the endpoint pages
/// show the bare key, so both are supported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, clap::ValueEnum)]
pub enum AuthScheme {
    #[default]
    Bearer,
    Raw,
}

/// One GET request: a path, its query parameters, and the cache TTL for its group.
#[derive(Debug, Clone)]
pub struct Request {
    path: String,
    query: Vec<(String, String)>,
    ttl: Duration,
    language: bool,
    metric: bool,
}

impl Request {
    pub fn new(path: impl Into<String>, ttl: Duration) -> Self {
        Self {
            path: path.into(),
            query: Vec::new(),
            ttl,
            language: true,
            metric: false,
        }
    }

    pub fn param(mut self, key: &str, value: impl ToString) -> Self {
        self.query.push((key.to_owned(), value.to_string()));
        self
    }

    pub fn opt_param<V: ToString>(self, key: &str, value: Option<V>) -> Self {
        match value {
            Some(v) => self.param(key, v),
            None => self,
        }
    }

    /// Adds `key=true` only when `value` is true, keeping URLs (and cache keys) short.
    pub fn flag(self, key: &str, value: bool) -> Self {
        if value {
            self.param(key, true)
        } else {
            self
        }
    }

    /// The endpoint does not take a `language` parameter.
    pub fn without_language(mut self) -> Self {
        self.language = false;
        self
    }

    /// The endpoint takes the client's `metric` setting.
    pub fn with_metric(mut self) -> Self {
        self.metric = true;
        self
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

#[derive(Debug)]
pub struct ClientBuilder {
    api_key: Option<String>,
    base_url: String,
    auth_scheme: AuthScheme,
    language: Option<String>,
    metric: bool,
    cache: Option<Cache>,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        Self {
            api_key: None,
            base_url: DEFAULT_BASE_URL.to_owned(),
            auth_scheme: AuthScheme::default(),
            language: None,
            metric: false,
            cache: None,
        }
    }
}

impl ClientBuilder {
    pub fn api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into().trim_end_matches('/').to_owned();
        self
    }
    pub fn auth_scheme(mut self, scheme: AuthScheme) -> Self {
        self.auth_scheme = scheme;
        self
    }
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }
    pub fn metric(mut self, metric: bool) -> Self {
        self.metric = metric;
        self
    }
    pub fn cache(mut self, cache: Option<Cache>) -> Self {
        self.cache = cache;
        self
    }

    pub fn build(self) -> Result<AccuWeatherClient> {
        let api_key = self
            .api_key
            .filter(|k| !k.trim().is_empty())
            .ok_or_else(|| {
                Error::Config(
                    "missing API key: pass --api-key or set ACCUWEATHER_API_KEY".to_owned(),
                )
            })?;
        let auth = match self.auth_scheme {
            AuthScheme::Bearer => format!("Bearer {api_key}"),
            AuthScheme::Raw => api_key,
        };
        let mut auth = HeaderValue::from_str(&auth)
            .map_err(|_| Error::Config("API key contains invalid characters".to_owned()))?;
        auth.set_sensitive(true);
        let mut headers = HeaderMap::new();
        headers.insert(AUTHORIZATION, auth);

        // The `gzip` feature makes reqwest send `Accept-Encoding: gzip` and decompress.
        let http = reqwest::Client::builder()
            .default_headers(headers)
            .gzip(true)
            .user_agent(concat!("clima/", env!("CARGO_PKG_VERSION")))
            .timeout(std::time::Duration::from_secs(30))
            .build()?;

        Ok(AccuWeatherClient {
            http,
            base_url: self.base_url,
            language: self.language,
            metric: self.metric,
            cache: self.cache,
        })
    }
}

#[derive(Debug, Clone)]
pub struct AccuWeatherClient {
    http: reqwest::Client,
    base_url: String,
    /// `None` means the user did not choose one; endpoints use their own default.
    language: Option<String>,
    metric: bool,
    cache: Option<Cache>,
}

impl AccuWeatherClient {
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// The language sent to endpoints: the configured one, or `en-us`.
    pub fn language(&self) -> &str {
        self.language.as_deref().unwrap_or(DEFAULT_LANGUAGE)
    }

    /// The language the user chose explicitly, if any.
    pub fn explicit_language(&self) -> Option<&str> {
        self.language.as_deref()
    }

    pub fn metric(&self) -> bool {
        self.metric
    }

    /// Sends a request and deserializes the JSON response, using the cache when configured.
    pub async fn get_json<T: DeserializeOwned>(&self, req: Request) -> Result<T> {
        let body = self.get_body(&req).await?;
        decode(&req.path, &body)
    }

    async fn get_body(&self, req: &Request) -> Result<String> {
        let mut query = req.query.clone();
        if req.language && !query.iter().any(|(k, _)| k == "language") {
            query.push(("language".to_owned(), self.language().to_owned()));
        }
        if req.metric && !query.iter().any(|(k, _)| k == "metric") {
            query.push(("metric".to_owned(), self.metric.to_string()));
        }

        let cache_key = Cache::key_for(&req.path, &query);
        if let Some(body) = self.cache.as_ref().and_then(|c| c.get(&cache_key)) {
            return Ok(body);
        }

        let url = format!("{}{}", self.base_url, req.path);
        let response = self.http.get(url).query(&query).send().await?;
        let status = response.status();
        let expires = response
            .headers()
            .get(EXPIRES)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let body = response.text().await?;

        if !status.is_success() {
            return Err(Error::from_status(status.as_u16(), &body));
        }

        if let Some(cache) = &self.cache {
            // Only cache bodies that are valid JSON, so a bad response is not replayed.
            if serde_json::from_str::<serde::de::IgnoredAny>(&body).is_ok() {
                let expires_at = Cache::expiry(expires.as_deref(), Utc::now(), req.ttl);
                // A cache write failure should not fail the request.
                let _ = cache.put(&cache_key, &body, expires_at);
            }
        }
        Ok(body)
    }
}

pub(crate) fn decode<T: DeserializeOwned>(endpoint: &str, body: &str) -> Result<T> {
    serde_json::from_str(body).map_err(|source| Error::Decode {
        endpoint: endpoint.to_owned(),
        source,
    })
}
