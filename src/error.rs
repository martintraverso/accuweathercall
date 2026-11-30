//! Error type for every operation in the crate.

use std::fmt;

/// `Code` / `Message` pair returned by the API in error bodies, when present.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApiDetail(pub Option<(String, String)>);

impl ApiDetail {
    /// Extracts `Code`/`Message` (or lowercase variants) from an error body.
    pub fn from_body(body: &str) -> Self {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(body) else {
            return Self(None);
        };
        let pick = |a: &str, b: &str| {
            value
                .get(a)
                .or_else(|| value.get(b))
                .and_then(|v| v.as_str())
                .map(str::to_owned)
        };
        match (pick("Code", "code"), pick("Message", "message")) {
            (None, None) => Self(None),
            (code, message) => Self(Some((
                code.unwrap_or_default(),
                message.unwrap_or_default(),
            ))),
        }
    }
}

impl fmt::Display for ApiDetail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.0 {
            Some((code, message)) => write!(f, ": {code} - {message}"),
            None => Ok(()),
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("API key invalid or missing (HTTP 401){0}")]
    Unauthorized(ApiDetail),

    #[error("endpoint not included in your plan or limit reached (HTTP 403){0}")]
    PlanLimit(ApiDetail),

    #[error("resource not found (HTTP 404){0}")]
    NotFound(ApiDetail),

    #[error("rate limit exceeded (HTTP 429){0}")]
    RateLimited(ApiDetail),

    #[error("bad request (HTTP 400){0}")]
    BadRequest(ApiDetail),

    #[error("AccuWeather server error (HTTP {status}){detail}")]
    Server { status: u16, detail: ApiDetail },

    #[error("unexpected HTTP status {status}{detail}")]
    Status { status: u16, detail: ApiDetail },

    #[error("network error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("could not decode response from {endpoint}: {source}")]
    Decode {
        endpoint: String,
        #[source]
        source: serde_json::Error,
    },

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("configuration error: {0}")]
    Config(String),

    #[error("invalid input: {0}")]
    InvalidInput(String),
}

impl Error {
    /// Maps a non-success HTTP status and its body to an error variant.
    pub fn from_status(status: u16, body: &str) -> Self {
        let detail = ApiDetail::from_body(body);
        match status {
            400 => Error::BadRequest(detail),
            401 => Error::Unauthorized(detail),
            403 => Error::PlanLimit(detail),
            404 => Error::NotFound(detail),
            429 => Error::RateLimited(detail),
            500..=599 => Error::Server { status, detail },
            _ => Error::Status { status, detail },
        }
    }
}

pub type Result<T, E = Error> = std::result::Result<T, E>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_mapping() {
        assert!(matches!(Error::from_status(400, ""), Error::BadRequest(_)));
        assert!(matches!(
            Error::from_status(401, ""),
            Error::Unauthorized(_)
        ));
        assert!(matches!(Error::from_status(403, ""), Error::PlanLimit(_)));
        assert!(matches!(Error::from_status(404, ""), Error::NotFound(_)));
        assert!(matches!(Error::from_status(429, ""), Error::RateLimited(_)));
        assert!(matches!(
            Error::from_status(503, ""),
            Error::Server { status: 503, .. }
        ));
        assert!(matches!(
            Error::from_status(418, ""),
            Error::Status { status: 418, .. }
        ));
    }

    #[test]
    fn api_detail_is_included_in_message() {
        let body =
            r#"{"Code":"Unauthorized","Message":"API authorization failed","Reference":"/x"}"#;
        let msg = Error::from_status(401, body).to_string();
        assert_eq!(
            msg,
            "API key invalid or missing (HTTP 401): Unauthorized - API authorization failed"
        );
    }

    #[test]
    fn non_json_body_has_no_detail() {
        assert_eq!(
            Error::from_status(429, "Too many").to_string(),
            "rate limit exceeded (HTTP 429)"
        );
    }
}
