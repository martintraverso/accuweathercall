//! Command-line definitions (clap).

use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

use clima::api::locations::{GeoKind, SearchKind};
use clima::client::{AuthScheme, DEFAULT_BASE_URL};
use clima::params::{AlarmDays, Days, Hours, IndexDays, IndexHours, LatLon, TopCities};

#[derive(Debug, Parser)]
#[command(
    name = "clima",
    version,
    about = "AccuWeather API client and daily weather report"
)]
pub struct Cli {
    #[command(flatten)]
    pub global: GlobalOpts,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Args)]
pub struct GlobalOpts {
    /// AccuWeather API key.
    #[arg(
        long,
        env = "ACCUWEATHER_API_KEY",
        hide_env_values = true,
        global = true
    )]
    pub api_key: Option<String>,

    /// Response language, e.g. es-es or en-us. Default: es-es for `report`, en-us otherwise.
    #[arg(long, global = true)]
    pub language: Option<String>,

    /// Metric units (forecast endpoints). `report` always uses metric.
    #[arg(long, global = true)]
    pub metric: bool,

    /// Do not read or write any cache.
    #[arg(long, global = true)]
    pub no_cache: bool,

    /// Print JSON instead of the human-readable output (commands that have one).
    #[arg(long, global = true)]
    pub json: bool,

    /// Directory for the response cache.
    #[arg(
        long,
        env = "CLIMA_CACHE_DIR",
        default_value = "share/cache",
        global = true
    )]
    pub cache_dir: PathBuf,

    /// API base URL (for testing).
    #[arg(long, env = "ACCUWEATHER_BASE_URL", default_value = DEFAULT_BASE_URL, global = true, hide = true)]
    pub base_url: String,

    /// How the key is sent in the Authorization header: `Bearer <key>` or the bare key.
    #[arg(long, env = "ACCUWEATHER_AUTH_SCHEME", value_enum, default_value_t = AuthScheme::Bearer, global = true)]
    pub auth_scheme: AuthScheme,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print the daily Slack-style report for every city in a cities file.
    Report {
        /// JSON file with countries and cities (see cities.example.json).
        cities: PathBuf,
        /// Root of the per-day forecast cache (share/YYYY/MM/DD/<code>.json).
        #[arg(long, default_value = "share")]
        legacy_dir: PathBuf,
        /// Add the current temperature and conditions to each city (1 extra call per city).
        #[arg(long)]
        with_current: bool,
        /// Add today's weather alarms to each city (1 extra call per city).
        #[arg(long)]
        with_alarms: bool,
    },

    /// Find locations and their location keys.
    #[command(subcommand)]
    Locations(LocationsCmd),

    /// Current conditions.
    #[command(subcommand)]
    Current(CurrentCmd),

    /// Daily and hourly forecasts.
    #[command(subcommand)]
    Forecast(ForecastCmd),

    /// Weather indices (values for a location, and metadata).
    #[command(subcommand)]
    Indices(IndicesCmd),

    /// Weather alarms (forecast thresholds for rain, snow, ice, wind, thunderstorms).
    Alarms {
        location_key: String,
        /// 1, 5, 10 or 15 days.
        #[arg(long, default_value = "1")]
        days: AlarmDays,
    },

    /// Minute-by-minute precipitation for the next 2 hours.
    #[command(subcommand)]
    Minutecast(MinutecastCmd),

    /// Translations of AccuWeather phrases.
    #[command(subcommand)]
    Translations(TranslationsCmd),

    /// Manage the response cache.
    #[command(subcommand)]
    Cache(CacheCmd),
}

#[derive(Debug, Subcommand)]
pub enum ForecastCmd {
    /// Daily forecast: 1, 5, 7, 10 or 15 days.
    Daily {
        location_key: String,
        #[arg(long, default_value = "1")]
        days: Days,
        #[arg(long)]
        details: bool,
    },
    /// Hourly forecast: 1, 12, 24, 72 or 120 hours.
    Hourly {
        location_key: String,
        #[arg(long, default_value = "12")]
        hours: Hours,
        #[arg(long)]
        details: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum MinutecastCmd {
    /// Forecast at a latitude,longitude, e.g. -34.9,-56.16.
    Forecast {
        #[arg(allow_hyphen_values = true)]
        at: LatLon,
        #[arg(long)]
        details: bool,
    },
    /// Radar reflectivity color scale.
    Colors {
        /// The simplified color bands.
        #[arg(long)]
        simple: bool,
    },
}

#[derive(Debug, Args)]
pub struct ScopeArgs {
    /// ISO country code, e.g. UY.
    #[arg(long)]
    pub country: Option<String>,
    /// Administrative area code, e.g. MO.
    #[arg(long)]
    pub admin: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum LocationsCmd {
    /// Text search for cities, postal codes, or points of interest.
    Search {
        query: String,
        #[arg(long, value_enum, default_value_t = SearchKind::Any)]
        kind: SearchKind,
        #[command(flatten)]
        scope: ScopeArgs,
        #[arg(long)]
        details: bool,
        /// Paging offset (sets of 25).
        #[arg(long)]
        offset: Option<i32>,
        /// 0 = always, 1 = never, 2 = no official match.
        #[arg(long, value_parser = clap::value_parser!(u8).range(0..=2))]
        alias: Option<u8>,
        /// Point-of-interest type (with --kind poi).
        #[arg(long)]
        poi_type: Option<String>,
    },
    /// Autocomplete (top 10 matches).
    Autocomplete {
        query: String,
        #[arg(long, value_enum, default_value_t = SearchKind::Any)]
        kind: SearchKind,
        #[arg(long)]
        country: Option<String>,
    },
    /// Locations at a latitude,longitude, e.g. -34.9,-56.16.
    Geo {
        #[arg(allow_hyphen_values = true)]
        at: LatLon,
        #[arg(long, value_enum, default_value_t = GeoKind::Cities)]
        kind: GeoKind,
        #[arg(long)]
        details: bool,
        #[arg(long)]
        top_level: bool,
    },
    /// Location of an IP address.
    Ip {
        ip: String,
        #[arg(long)]
        details: bool,
    },
    /// Location by key.
    Get {
        location_key: String,
        #[arg(long)]
        details: bool,
    },
    /// Neighbouring cities of a location.
    Neighbors {
        location_key: String,
        #[arg(long)]
        details: bool,
    },
    /// Translate a city name.
    Translate {
        query: String,
        #[command(flatten)]
        scope: ScopeArgs,
    },
    /// List regions.
    Regions,
    /// List countries, optionally in one region.
    Countries {
        #[arg(long)]
        region: Option<String>,
    },
    /// One country in a region.
    Country { region: String, country: String },
    /// List administrative areas, optionally of one country.
    Adminareas {
        #[arg(long)]
        country: Option<String>,
        #[arg(long)]
        offset: Option<i32>,
    },
    /// Top cities worldwide (50, 100, 150) or in a region.
    Topcities {
        #[arg(long, default_value = "50", conflicts_with = "region")]
        count: TopCities,
        #[arg(long)]
        region: Option<String>,
        #[arg(long)]
        details: bool,
    },
}

#[derive(Debug, Subcommand)]
pub enum CurrentCmd {
    /// Current conditions for a location.
    Get {
        location_key: String,
        #[arg(long)]
        details: bool,
        #[arg(long)]
        photos: bool,
    },
    /// Past 6 hours of conditions (or 24 with --last-24h).
    Historical {
        location_key: String,
        #[arg(long)]
        last_24h: bool,
        #[arg(long)]
        details: bool,
    },
    /// Current conditions for the top 50, 100, or 150 cities.
    Topcities {
        #[arg(long, default_value = "50")]
        count: TopCities,
    },
}

#[derive(Debug, Subcommand)]
pub enum IndicesCmd {
    /// Daily index values for a location: 1, 5, 10 or 15 days.
    Daily {
        location_key: String,
        #[arg(long, default_value = "1")]
        days: IndexDays,
        /// Only indices in this group.
        #[arg(long, conflicts_with = "index")]
        group: Option<i32>,
        /// Only this index.
        #[arg(long)]
        index: Option<i32>,
        #[arg(long)]
        details: bool,
    },
    /// Hourly index values for a location: 1, 12, 24, 72, 120, 240 or 360 hours.
    Hourly {
        location_key: String,
        #[arg(long, default_value = "12")]
        hours: IndexHours,
        /// Only this index.
        #[arg(long, conflicts_with = "grouped")]
        index: Option<i32>,
        /// Group related indices together (the API's `groups=true`).
        #[arg(long)]
        grouped: bool,
        #[arg(long)]
        details: bool,
    },
    /// Index metadata.
    #[command(subcommand)]
    Meta(IndicesMetaCmd),
}

#[derive(Debug, Subcommand)]
pub enum IndicesMetaCmd {
    /// All daily indices, or one with --index.
    Daily {
        #[arg(long)]
        index: Option<i32>,
    },
    /// All hourly indices, or one with --index.
    Hourly {
        #[arg(long)]
        index: Option<i32>,
    },
    /// All index groups, or the indices in one with --group.
    Groups {
        #[arg(long)]
        group: Option<i32>,
    },
}

#[derive(Debug, Subcommand)]
pub enum TranslationsCmd {
    /// List translation groups.
    Groups,
    /// Translations in one group.
    Group { group_id: i32 },
    /// Supported languages.
    Languages,
    /// Convert a language code to its ID (--code en-us) or an ID to its code (--id 1).
    Language {
        #[arg(long, conflicts_with = "id", required_unless_present = "id")]
        code: Option<String>,
        #[arg(long)]
        id: Option<i32>,
    },
}

#[derive(Debug, Subcommand)]
pub enum CacheCmd {
    /// Delete every cached response.
    Clear,
}
