mod cli;

use clap::Parser;
use serde::Serialize;
use std::io::{self, Write};
use std::process::ExitCode;

use cli::*;
use clima::api::indices::{IndexRange, IndexSelector};
use clima::api::lightning::{BoundingBox, HistoricalQuery};
use clima::api::locations::{GeoKind, Scope, SearchOptions};
use clima::api::tropical::{ForecastOptions, PositionOptions, StormId};
use clima::models::{Alert, DailyAlarm, ImageryMaps, Location, LocationBase, MinuteForecast};
use clima::output::to_pretty_json;
use clima::params::{Days, Hours, IndexDays, IndexHours};
use clima::report::{self, ReportOptions};
use clima::{AccuWeatherClient, Cache, Error, Result};

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let hint = plan_hint(&cli.command);
    match run(cli).await {
        Ok(code) => code,
        Err(e) => {
            eprintln!("error: {e}");
            if matches!(e, Error::PlanLimit(_)) {
                eprintln!("hint: {hint}");
            }
            ExitCode::FAILURE
        }
    }
}

/// Which AccuWeather plan an endpoint needs, from the pricing table in the docs. Shown when the
/// API answers 403.
fn plan_hint(cmd: &Command) -> &'static str {
    const GENERIC: &str = "this endpoint may need a higher AccuWeather plan, or today's call \
                           limit was reached; see https://developer.accuweather.com/";
    match cmd {
        Command::Forecast(ForecastCmd::Daily {
            days: Days::Ten, ..
        })
        | Command::Forecast(ForecastCmd::Hourly {
            hours: Hours::SeventyTwo,
            ..
        }) => "this forecast range needs the Prime plan or higher",
        Command::Forecast(ForecastCmd::Daily {
            days: Days::Fifteen,
            ..
        })
        | Command::Forecast(ForecastCmd::Hourly {
            hours: Hours::OneTwenty,
            ..
        }) => "this forecast range needs the Elite plan or higher",
        Command::Indices(IndicesCmd::Daily {
            days: IndexDays::Fifteen,
            ..
        }) => "15-day indices need the Elite plan or higher",
        Command::Indices(IndicesCmd::Daily { .. }) => {
            "location indices need the Standard plan or higher"
        }
        Command::Indices(IndicesCmd::Hourly {
            hours: IndexHours::TwoForty | IndexHours::ThreeSixty,
            ..
        }) => "240- and 360-hour indices are limited to higher plans (locked in the docs)",
        Command::Minutecast(_) => {
            "MinuteCast is billed separately from Core Weather (free tier: 50 calls a day)"
        }
        Command::Alerts { .. } | Command::Imagery { .. } | Command::Tropical(_) => {
            "alerts, imagery and tropical data need the Prime plan or higher"
        }
        Command::Lightning(_) => {
            "lightning is a separate product (free tier: 50 calls a day); most endpoints are \
             Enterprise-only"
        }
        _ => GENERIC,
    }
}

/// Builds the client. `default_language` applies only when `--language` is not given; `None`
/// lets each endpoint use its own default.
fn build_client(
    g: &GlobalOpts,
    default_language: Option<&str>,
    metric: bool,
) -> Result<AccuWeatherClient> {
    let mut builder = AccuWeatherClient::builder()
        .api_key(g.api_key.clone().unwrap_or_default())
        .base_url(&g.base_url)
        .auth_scheme(g.auth_scheme)
        .metric(metric)
        .cache((!g.no_cache).then(|| Cache::new(&g.cache_dir)));
    if let Some(lang) = g.language.as_deref().or(default_language) {
        builder = builder.language(lang);
    }
    builder.build()
}

fn print_json<T: Serialize>(value: &T) -> Result<()> {
    let text = to_pretty_json(value).map_err(io::Error::other)?;
    writeln!(io::stdout().lock(), "{text}")?;
    Ok(())
}

fn print_alarms(days: &[DailyAlarm], json: bool) -> Result<()> {
    if json {
        return print_json(&days);
    }
    let mut out = io::stdout().lock();
    if days.iter().all(|d| d.alarms.is_empty()) {
        writeln!(out, "No alarms.")?;
        return Ok(());
    }
    for day in days {
        let date = day.date.as_deref().unwrap_or("?");
        let date = date.get(..10).unwrap_or(date);
        if day.alarms.is_empty() {
            writeln!(out, "{date}  no alarms")?;
            continue;
        }
        for a in &day.alarms {
            let fmt = |v: &Option<clima::models::MetricImperial>| {
                v.as_ref()
                    .map(|v| {
                        let m = &v.metric;
                        format!(
                            "{} {}",
                            m.value.map_or("?".into(), |x| x.to_string()),
                            m.unit.as_deref().unwrap_or("")
                        )
                    })
                    .unwrap_or_else(|| "-".into())
            };
            writeln!(
                out,
                "{date}  {:<24} {:>10}  (day {}, night {})",
                a.alarm_type,
                fmt(&a.value),
                fmt(&a.day),
                fmt(&a.night)
            )?;
        }
    }
    Ok(())
}

fn print_alerts(alerts: &[Alert], json: bool) -> Result<()> {
    if json {
        return print_json(&alerts);
    }
    let mut out = io::stdout().lock();
    if alerts.is_empty() {
        writeln!(out, "No active alerts.")?;
        return Ok(());
    }
    for a in alerts {
        let title = a.description.as_ref().map(|d| d.best()).unwrap_or("Alert");
        let color = a
            .color
            .as_ref()
            .and_then(|c| c.name.as_deref())
            .unwrap_or("-");
        writeln!(
            out,
            "{title} [priority {}, {}, {color}]",
            a.priority.map_or("?".into(), |p| p.to_string()),
            a.category.as_deref().unwrap_or("-"),
        )?;
        for area in &a.area {
            writeln!(
                out,
                "  {}: {} -> {}",
                area.name.as_deref().unwrap_or("?"),
                area.start_time.as_deref().unwrap_or("?"),
                area.end_time.as_deref().unwrap_or("?"),
            )?;
            if let Some(summary) = area.summary.as_deref() {
                writeln!(out, "    {summary}")?;
            }
        }
        if let Some(source) = a.source.as_deref() {
            writeln!(out, "  Source: {source}")?;
        }
        // The API requires the disclaimer to be shown with the alert.
        if let Some(disclaimer) = a.disclaimer.as_deref() {
            writeln!(out, "  Disclaimer: {disclaimer}")?;
        }
        if let Some(link) = a.link.as_deref() {
            writeln!(out, "  {link}")?;
        }
    }
    Ok(())
}

fn print_imagery(maps: &ImageryMaps, json: bool) -> Result<()> {
    if json {
        return print_json(maps);
    }
    let mut out = io::stdout().lock();
    for (label, set) in [("Radar", &maps.radar), ("Satellite", &maps.satellite)] {
        match set {
            Some(set) if !set.images.is_empty() => {
                writeln!(out, "{label} ({}):", set.size.as_deref().unwrap_or("?"))?;
                for img in &set.images {
                    writeln!(out, "  {}  {}", img.date.as_deref().unwrap_or("?"), img.url)?;
                }
            }
            _ => writeln!(out, "{label}: not available for this location")?,
        }
    }
    Ok(())
}

fn print_minutecast(f: &MinuteForecast, json: bool) -> Result<()> {
    if json {
        return print_json(f);
    }
    let mut out = io::stdout().lock();
    writeln!(out, "{}", f.summary.phrase)?;
    for s in &f.summaries {
        writeln!(
            out,
            "  min {:>3}-{:<3}  {}",
            s.start_minute,
            s.end_minute,
            s.phrase()
        )?;
    }
    Ok(())
}

/// One row per location: key, name, admin area, country. Used to fill in cities files.
trait LocationRow {
    fn row(&self) -> [String; 4];
}

fn name(n: &Option<String>) -> String {
    n.clone().unwrap_or_default()
}

impl LocationRow for Location {
    fn row(&self) -> [String; 4] {
        [
            self.key.clone(),
            name(&self.localized_name),
            self.administrative_area
                .as_ref()
                .map(|a| name(&a.localized_name))
                .unwrap_or_default(),
            self.country
                .as_ref()
                .map(|c| name(&c.localized_name))
                .unwrap_or_default(),
        ]
    }
}

impl LocationRow for LocationBase {
    fn row(&self) -> [String; 4] {
        [
            self.key.clone(),
            name(&self.localized_name),
            self.administrative_area
                .as_ref()
                .map(|a| name(&a.localized_name))
                .unwrap_or_default(),
            self.country
                .as_ref()
                .map(|c| name(&c.localized_name))
                .unwrap_or_default(),
        ]
    }
}

fn print_locations<T: LocationRow + Serialize>(items: &[T], json: bool) -> Result<()> {
    if json {
        return print_json(&items);
    }
    let mut out = io::stdout().lock();
    if items.is_empty() {
        writeln!(out, "No locations found.")?;
        return Ok(());
    }
    let rows: Vec<[String; 4]> = items.iter().map(LocationRow::row).collect();
    let header = ["KEY", "NAME", "ADMIN AREA", "COUNTRY"];
    let width = |i: usize| {
        rows.iter()
            .map(|r| r[i].chars().count())
            .chain([header[i].len()])
            .max()
            .unwrap_or(0)
    };
    let (w0, w1, w2) = (width(0), width(1), width(2));
    writeln!(
        out,
        "{:w0$}  {:w1$}  {:w2$}  {}",
        header[0], header[1], header[2], header[3]
    )?;
    for r in rows {
        writeln!(out, "{:w0$}  {:w1$}  {:w2$}  {}", r[0], r[1], r[2], r[3])?;
    }
    Ok(())
}

fn scope(s: ScopeArgs) -> Scope {
    Scope {
        country_code: s.country,
        admin_code: s.admin,
    }
}

fn selector(group: Option<i32>, index: Option<i32>, grouped: bool) -> IndexSelector {
    match (group, index, grouped) {
        (Some(g), _, _) => IndexSelector::Group(g),
        (None, Some(i), _) => IndexSelector::Index(i),
        (None, None, true) => IndexSelector::Grouped,
        (None, None, false) => IndexSelector::All,
    }
}

async fn run(cli: Cli) -> Result<ExitCode> {
    let g = &cli.global;
    match cli.command {
        Command::Cache(CacheCmd::Clear) => {
            let removed = Cache::new(&g.cache_dir).clear()?;
            println!(
                "Removed {removed} cache entries from {}",
                g.cache_dir.display()
            );
        }

        Command::Report {
            cities,
            legacy_dir,
            with_current,
            with_alarms,
        } => {
            let countries = report::load_cities(&cities)?;
            let client = build_client(g, Some("es-es"), true)?;
            let opts = ReportOptions {
                legacy_cache_root: (!g.no_cache).then_some(legacy_dir),
                date: chrono::Utc::now(),
                with_current,
                with_alarms,
            };
            if g.json {
                let mut all = Vec::new();
                for city in countries.iter().flat_map(|c| &c.cities) {
                    all.push(report::fetch_city(&client, &city.code, &opts).await?);
                }
                print_json(&all)?;
            } else {
                let summary =
                    report::run(&client, &countries, &opts, &mut io::stdout().lock()).await?;
                if summary.failed > 0 {
                    eprintln!("{} of {} cities failed", summary.failed, summary.cities);
                    return Ok(ExitCode::FAILURE);
                }
            }
        }

        Command::Locations(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let l = client.locations();
            match cmd {
                LocationsCmd::Search {
                    query,
                    kind,
                    scope: s,
                    details,
                    offset,
                    alias,
                    poi_type,
                } => {
                    let opts = SearchOptions {
                        details,
                        offset,
                        alias,
                        poi_type,
                    };
                    print_locations(&l.search(kind, &query, &scope(s), &opts).await?, g.json)?
                }
                LocationsCmd::Autocomplete {
                    query,
                    kind,
                    country,
                } => print_locations(
                    &l.autocomplete(kind, &query, country.as_deref()).await?,
                    g.json,
                )?,
                LocationsCmd::Geo {
                    at,
                    kind,
                    details,
                    top_level,
                } => match kind {
                    GeoKind::Any => {
                        print_locations(&l.geoposition(at, details, top_level).await?, g.json)?
                    }
                    GeoKind::Cities => print_locations(
                        &[l.city_by_geoposition(at, details, top_level).await?],
                        g.json,
                    )?,
                    GeoKind::Poi => print_locations(
                        &[l.poi_by_geoposition(at, details, top_level).await?],
                        g.json,
                    )?,
                },
                LocationsCmd::Ip { ip, details } => {
                    print_locations(&[l.by_ip(&ip, details).await?], g.json)?
                }
                LocationsCmd::Get {
                    location_key,
                    details,
                } => print_json(&l.get(&location_key, details).await?)?,
                LocationsCmd::Neighbors {
                    location_key,
                    details,
                } => print_locations(&l.neighbors(&location_key, details).await?, g.json)?,
                LocationsCmd::Translate { query, scope: s } => print_locations(
                    &l.translate(&query, &scope(s), &SearchOptions::default())
                        .await?,
                    g.json,
                )?,
                LocationsCmd::Regions => print_json(&l.regions().await?)?,
                LocationsCmd::Countries { region } => {
                    print_json(&l.countries(region.as_deref()).await?)?
                }
                LocationsCmd::Country { region, country } => {
                    print_json(&l.country(&region, &country).await?)?
                }
                LocationsCmd::Adminareas { country, offset } => {
                    print_json(&l.admin_areas(country.as_deref(), offset).await?)?
                }
                LocationsCmd::Topcities {
                    count,
                    region,
                    details,
                } => match region {
                    Some(r) => {
                        print_locations(&l.top_cities_by_region(&r, details).await?, g.json)?
                    }
                    None => print_locations(&l.top_cities(count, details).await?, g.json)?,
                },
            }
        }

        Command::Current(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let c = client.current();
            match cmd {
                CurrentCmd::Get {
                    location_key,
                    details,
                    photos,
                } => print_json(&c.get(&location_key, details, photos).await?)?,
                CurrentCmd::Historical {
                    location_key,
                    last_24h,
                    details,
                } => print_json(&c.historical(&location_key, last_24h, details).await?)?,
                CurrentCmd::Topcities { count } => print_json(&c.top_cities(count).await?)?,
            }
        }

        Command::Forecast(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let f = client.forecasts();
            match cmd {
                ForecastCmd::Daily {
                    location_key,
                    days,
                    details,
                } => print_json(&f.daily(&location_key, days, details).await?)?,
                ForecastCmd::Hourly {
                    location_key,
                    hours,
                    details,
                } => print_json(&f.hourly(&location_key, hours, details).await?)?,
            }
        }

        Command::Indices(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let i = client.indices();
            match cmd {
                IndicesCmd::Daily {
                    location_key,
                    days,
                    group,
                    index,
                    details,
                } => print_json(
                    &i.for_location(
                        &location_key,
                        IndexRange::Daily(days),
                        selector(group, index, false),
                        details,
                    )
                    .await?,
                )?,
                IndicesCmd::Hourly {
                    location_key,
                    hours,
                    index,
                    grouped,
                    details,
                } => print_json(
                    &i.for_location(
                        &location_key,
                        IndexRange::Hourly(hours),
                        selector(None, index, grouped),
                        details,
                    )
                    .await?,
                )?,
                IndicesCmd::Meta(IndicesMetaCmd::Daily { index: None }) => {
                    print_json(&i.daily_metadata().await?)?
                }
                IndicesCmd::Meta(IndicesMetaCmd::Daily { index: Some(id) }) => {
                    print_json(&i.daily_index_metadata(id).await?)?
                }
                IndicesCmd::Meta(IndicesMetaCmd::Hourly { index: None }) => {
                    print_json(&i.hourly_metadata().await?)?
                }
                IndicesCmd::Meta(IndicesMetaCmd::Hourly { index: Some(id) }) => {
                    print_json(&i.hourly_index_metadata(id).await?)?
                }
                IndicesCmd::Meta(IndicesMetaCmd::Groups { group: None }) => {
                    print_json(&i.groups().await?)?
                }
                IndicesCmd::Meta(IndicesMetaCmd::Groups { group: Some(id) }) => {
                    print_json(&i.group(id).await?)?
                }
            }
        }

        Command::Translations(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let t = client.translations();
            match cmd {
                TranslationsCmd::Groups => print_json(&t.groups().await?)?,
                TranslationsCmd::Group { group_id } => print_json(&t.group(group_id).await?)?,
                TranslationsCmd::Languages => print_json(&t.languages().await?)?,
                TranslationsCmd::Language {
                    code: Some(code), ..
                } => {
                    println!("{}", t.language_id(&code).await?)
                }
                TranslationsCmd::Language { id: Some(id), .. } => {
                    println!("{}", t.language_code(id).await?)
                }
                TranslationsCmd::Language { .. } => {
                    return Err(Error::InvalidInput("pass --code or --id".to_owned()))
                }
            }
        }

        Command::Alarms { location_key, days } => {
            let client = build_client(g, None, g.metric)?;
            print_alarms(&client.alarms().daily(&location_key, days).await?, g.json)?
        }

        Command::Minutecast(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let m = client.minutecast();
            match cmd {
                MinutecastCmd::Forecast { at, details } => {
                    print_minutecast(&m.forecast(at, details).await?, g.json)?
                }
                MinutecastCmd::Colors { simple: false } => print_json(&m.colors().await?)?,
                MinutecastCmd::Colors { simple: true } => print_json(&m.simple_colors().await?)?,
            }
        }

        Command::Alerts {
            location_key,
            details,
        } => {
            let client = build_client(g, None, g.metric)?;
            print_alerts(
                &client.alerts().for_location(&location_key, details).await?,
                g.json,
            )?
        }

        Command::Imagery { location_key, size } => {
            let client = build_client(g, None, g.metric)?;
            print_imagery(&client.imagery().maps(&location_key, size).await?, g.json)?
        }

        Command::Tropical(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let t = client.tropical();
            match cmd {
                TropicalCmd::Active {
                    basin: Some(b),
                    gov_id: Some(id),
                } => print_json(&t.active_storm(b, id).await?)?,
                TropicalCmd::Active { basin, .. } => print_json(&t.active(basin).await?)?,
                TropicalCmd::Storms {
                    year,
                    basin: Some(basin),
                    gov_id: Some(gov_id),
                    details,
                } => print_json(
                    &t.storm(
                        StormId {
                            year,
                            basin,
                            gov_id,
                        },
                        details,
                    )
                    .await?,
                )?,
                TropicalCmd::Storms {
                    year,
                    basin,
                    details,
                    ..
                } => print_json(&t.storms(year, basin, details).await?)?,
                TropicalCmd::Statuses { basin, details } => {
                    print_json(&t.statuses(basin, details).await?)?
                }
                TropicalCmd::Positions {
                    storm,
                    current,
                    details,
                    no_landmarks,
                    radii_geometry,
                } => {
                    let id = StormId {
                        year: storm.year,
                        basin: storm.basin,
                        gov_id: storm.gov_id,
                    };
                    let opts = PositionOptions {
                        details,
                        include_landmarks: !no_landmarks,
                        radii_geometry,
                    };
                    if current {
                        print_json(&t.current_position(id, opts).await?)?
                    } else {
                        print_json(&t.positions(id, opts).await?)?
                    }
                }
                TropicalCmd::Forecasts {
                    storm,
                    details,
                    window_geometry,
                    radii_geometry,
                } => {
                    let id = StormId {
                        year: storm.year,
                        basin: storm.basin,
                        gov_id: storm.gov_id,
                    };
                    let opts = ForecastOptions {
                        details,
                        window_geometry,
                        radii_geometry,
                    };
                    print_json(&t.forecasts(id, opts).await?)?
                }
            }
        }

        Command::Lightning(cmd) => {
            let client = build_client(g, None, g.metric)?;
            let l = client.lightning();
            match cmd {
                LightningCmd::Forecast { at } => print_json(&l.forecast(at).await?)?,
                LightningCmd::Recent {
                    at,
                    interval,
                    radius,
                } => print_json(&l.recent(at, interval, radius).await?)?,
                LightningCmd::Bbox {
                    upper_left,
                    lower_right,
                    interval,
                    page,
                } => {
                    let bbox = BoundingBox::new(upper_left, lower_right)?;
                    print_json(&l.bounding_box(bbox, interval, page).await?)?
                }
                LightningCmd::Historical {
                    at,
                    start,
                    radius,
                    strike_type,
                    details,
                    page,
                    all_pages,
                } => {
                    let query = HistoricalQuery {
                        at,
                        start_date: start,
                        distance_radius: radius,
                        strike_type,
                        details,
                    };
                    if all_pages {
                        print_json(&l.historical_all(&query).await?)?
                    } else {
                        print_json(&l.historical(&query, page).await?)?
                    }
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}
