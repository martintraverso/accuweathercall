//! `clima`: a client library and CLI for the AccuWeather API.
//!
//! ```no_run
//! # async fn demo() -> clima::Result<()> {
//! use clima::{AccuWeatherClient, params::Days};
//!
//! let client = AccuWeatherClient::builder().api_key("KEY").language("es-es").metric(true).build()?;
//! let forecast = client.forecasts().daily("349269", Days::Five, false).await?;
//! println!("{}", forecast.headline.text);
//! # Ok(()) }
//! ```

pub mod api;
pub mod cache;
pub mod client;
pub mod error;
pub mod models;
pub mod output;
pub mod params;
pub mod report;

pub use cache::Cache;
pub use client::{AccuWeatherClient, AuthScheme, ClientBuilder, Request};
pub use error::{ApiDetail, Error, Result};
