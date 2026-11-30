# clima: AccuWeather API client and daily weather report

A **Rust** command-line tool and library for the [AccuWeather API](https://developer.accuweather.com/).

It started as a daily weather report: for a list of cities grouped by country, it prints today's
forecast in **Spanish** with emoji shortcodes such as `:soleado:`, ready to paste into a chat tool
(for example, Slack in Spanish). It is growing into a client for every AccuWeather endpoint; see
[docs/plan.md](docs/plan.md) and [docs/acceptance_criteria.md](docs/acceptance_criteria.md).

## Setup

Building needs Rust (stable) and a C toolchain (`build-essential` on Debian/Ubuntu).

```sh
cargo build --release
export ACCUWEATHER_API_KEY=your-key   # or pass --api-key on each call
```

The key is sent in the `Authorization` header over HTTPS. AccuWeather's docs show both
`Bearer <key>` (the default here) and the bare key. If you get a 401, try `--auth-scheme raw` or
`ACCUWEATHER_AUTH_SCHEME=raw`.

## Global options

| Option | Description |
|---|---|
| `--api-key KEY` | API key. Default: `ACCUWEATHER_API_KEY`. |
| `--language LANG` | Response language, e.g. `es-es`. Default: `es-es` for `report`, `en-us` otherwise. |
| `--metric` | Metric units for forecasts (`report` always uses metric). |
| `--no-cache` | Don't read or write the cache. |
| `--json` | JSON output for commands that print a table or report. |
| `--cache-dir DIR` | Cache location. Default: `share/cache` (`CLIMA_CACHE_DIR`). |
| `--auth-scheme bearer\|raw` | How the key goes in the `Authorization` header. |

Run `clima --help` or `clima <command> --help` for every option.

## Commands

The plan column shows the cheapest AccuWeather Core Weather plan that should include the
endpoint, based on the pricing table in the docs. Commands print pretty JSON unless noted. When
the API answers 403, the error is followed by a `hint:` line naming the plan the endpoint needs.

### `report`: daily Slack-style report

```sh
clima report cities.json
```

`cities.json` is a JSON array of countries. Copy [`cities.example.json`](cities.example.json) and
fill in each city's AccuWeather location key (find it with `clima locations search`).

```json
[
  { "name": "Uruguay", "flag": ":flag-uy:",
    "cities": [ { "name": "Montevideo", "code": "<location key>" } ] }
]
```

Output for each city:

```
Uruguay :flag-uy:
Montevideo
<AccuWeather headline>
Máxima: 24 C| Mínima: 15.2 C
Día :sol_tras_nubes_lluvia: (Nublado con chubascos) | Noche :luna_llena_con_cara: (Mayormente despejado)
Más información: http://www.accuweather.com/...
***************************
```

Each forecast is saved to `share/YYYY/MM/DD/<code>.json`, and a run later the same day reuses it.
If a city fails, the report prints the reason and moves on; the exit code is then non-zero.
Plan: Free/Starter.

Optional extra lines for each city (one extra API call per city each):

```sh
clima report cities.json --with-current --with-alarms
```

```
Ahora: 23.1 C :soleado:, Mostly sunny
Alarmas: Rain 25.4 mm, WindGust 70.4 km/h
```

They appear before the `Más información` line. If one of these calls fails, the line says
`no disponible` with the reason, and the city still counts as a success.

### `locations`: find location keys

| Command | Endpoint | Plan |
|---|---|---|
| `locations search <q> [--kind any\|cities\|postal-codes\|poi] [--country UY] [--admin MO] [--offset N] [--alias 0-2] [--poi-type T] [--details]` | `/locations/v1/[cities\|postalcodes\|poi]/[{country}/[{admin}/]]search` | Free |
| `locations autocomplete <q> [--kind] [--country]` | `/locations/v1/[cities\|poi]/[{country}/]autocomplete` | Free |
| `locations geo <lat,lon> [--kind any\|cities\|poi] [--top-level]` | `/locations/v1/[cities\|poi/]geoposition/search` | Free |
| `locations ip <ip>` | `/locations/v1/cities/ipaddress` | Free |
| `locations get <key>` | `/locations/v1/{key}` | Free |
| `locations neighbors <key>` | `/locations/v1/cities/neighbors/{key}` | Free |
| `locations translate <q> [--country] [--admin]` | `/locations/v1/cities/[{country}/[{admin}/]]translate` | Free |
| `locations regions` | `/locations/v1/regions` | Free |
| `locations countries [--region SAM]` | `/locations/v1/countries[/{region}]` | Free |
| `locations country <region> <country>` | `/locations/v1/countries/{region}/{country}` | Free |
| `locations adminareas [--country UY] [--offset N]` | `/locations/v1/adminareas[/{country}]` | Free |
| `locations topcities [--count 50\|100\|150 \| --region SAM]` | `/locations/v1/topcities/...` | Free |

Commands that return locations print a table (add `--json` for the full objects):

```sh
$ clima locations search Montevideo --country UY
KEY     NAME        ADMIN AREA  COUNTRY
349269  Montevideo  Montevideo  Uruguay
```

### `current`: current conditions

| Command | Endpoint | Plan |
|---|---|---|
| `current get <key> [--details] [--photos]` | `/currentconditions/v1/{key}` | Starter |
| `current historical <key> [--last-24h]` | `/currentconditions/v1/{key}/historical[/24]` | Starter |
| `current topcities [--count 50\|100\|150]` | `/currentconditions/v1/topcities/{n}` | Starter |

### `forecast`: daily and hourly forecasts

| Command | Endpoint | Plan |
|---|---|---|
| `forecast daily <key> --days 1\|5\|7 [--details]` | `/forecasts/v1/daily/{n}day/{key}` | Starter |
| `forecast daily <key> --days 10\|15` | same | Prime / Elite |
| `forecast hourly <key> --hours 1\|12\|24 [--details]` | `/forecasts/v1/hourly/{n}hour/{key}` | Starter |
| `forecast hourly <key> --hours 72\|120` | same | Prime / Elite |

### `indices`: weather indices

| Command | Endpoint | Plan |
|---|---|---|
| `indices daily <key> --days 1\|5\|10\|15 [--group G \| --index I]` | `/indices/v1/daily/{n}day/{key}[/groups/{G}\|/{I}]` | Standard (15 days: Elite) |
| `indices hourly <key> --hours 1\|12\|24\|72\|120\|240\|360 [--index I \| --grouped]` | `/indices/v1/hourly/{n}hour/{key}[/{I}]` (`--grouped` sends `groups=true`) | Standard+ (240/360h: higher) |
| `indices meta daily [--index I]` | `/indices/v1/daily[/{I}]` | Free |
| `indices meta hourly [--index I]` | `/indices/v1/hourly[/{I}]` | Free |
| `indices meta groups [--group G]` | `/indices/v1/daily/groups[/{G}]` | Free |

### `alarms`

| Command | Endpoint | Plan |
|---|---|---|
| `alarms <key> [--days 1\|5\|10\|15]` | `/alarms/v1/{n}day/{key}` | not stated in the docs |

Prints one line per alarm (rain, snow, ice, sustained wind, wind gust, thunderstorm probability),
or `No alarms.`:

```
2026-11-30  Rain                        25.4 mm  (day 20.3 mm, night 5.1 mm)
```

### `minutecast`: next 2 hours of precipitation

MinuteCast is billed separately from Core Weather (free tier: 50 calls a day). Its default
language is `en`.

| Command | Endpoint |
|---|---|
| `minutecast forecast <lat,lon> [--details]` | `/forecasts/v1/minute?q=lat,lon` |
| `minutecast colors [--simple]` | `/forecasts/v1/minute/colors[/simple]` |

```
$ clima minutecast forecast -34.9,-56.16
Light rain ending in 25 min
  min   0-24   Light rain
  min  25-119  No precipitation
```

### `alerts`: severe weather alerts

| Command | Endpoint | Plan |
|---|---|---|
| `alerts <key> [--details]` | `/alerts/v1/{key}` | Prime |

Prints each alert with its priority, category, color, the areas it covers and their start and
end times. The source's disclaimer is always printed, as AccuWeather requires. With no alerts it
prints `No active alerts.`

### `imagery`: radar and satellite maps

| Command | Endpoint | Plan |
|---|---|---|
| `imagery <key> [--size 480x480\|640x480\|1024x1024]` | `/imagery/v1/maps/radsat/{size}/{key}` | Prime |

Prints the image URLs with their times. Radar isn't available everywhere; when it is missing,
the output says so.

### `tropical`: tropical cyclones

Basins: `AL`, `CP`, `EP`, `NI`, `NP`, `SI`, `SP`. Plan: Prime.

| Command | Endpoint |
|---|---|
| `tropical active [--basin B [--gov-id N]]` | `/tropical/v1/gov/storms/active[/{basin}[/{govId}]]` |
| `tropical storms <year> [--basin B [--gov-id N]] [--details]` | `/tropical/v1/gov/storms/{year}[/{basin}[/{govId}]]` |
| `tropical statuses [--basin B] [--details]` | `/tropical/v1/gov/storms/statuses[/{basin}]` |
| `tropical positions <year> <basin> <govId> [--current] [--no-landmarks] [--radii-geometry]` | `.../{year}/{basin}/{govId}/positions[/current]` |
| `tropical forecasts <year> <basin> <govId> [--window-geometry] [--radii-geometry]` | `.../{year}/{basin}/{govId}/forecasts` |

### `lightning`

Lightning is a separate product (free tier: 50 calls a day; most endpoints are Enterprise-only).
Arguments are checked before any request is sent.

| Command | Endpoint | Checks |
|---|---|---|
| `lightning forecast <lat,lon>` | `/lightning/v1/forecasts/geoposition` | Point must be within the coverage area: latitude 20 to 55, longitude -130 to -60 |
| `lightning recent <lat,lon> [--interval 5\|15\|30\|60\|120] [--radius MILES]` | `/lightning/v1/{n}min/geoposition/radius.geojson` | Radius 1 to 60 miles |
| `lightning bbox --upper-left LAT,LON --lower-right LAT,LON [--interval N] [--page P]` | `/lightning/v1/{n}min/geoposition/points.geojson` | Upper-left must be north-west of lower-right |
| `lightning historical <lat,lon> --start 2024-08-25T00:00:00+00:00 [--radius M] [--strike-type ic\|cg] [--page P \| --all-pages]` | `/lightning/v1/historical/geoposition/radius` | ISO 8601 start with offset; radius 1 to 60 miles |

Results come in pages of 5000 strikes (`--page 0` is the first). `--all-pages` fetches pages until
it has `totalCount` strikes.

### `translations`

| Command | Endpoint | Plan |
|---|---|---|
| `translations groups` | `/translations/v1/groups` | Free |
| `translations group <id>` | `/translations/v1/groups/{id}` | Free |
| `translations languages` | `/translations/v1/languages` | Free |
| `translations language --code en-us` \| `--id 1` | `/translations/v1/languages/code/{code}`, `/languages/id/{id}` | Free |

### `cache`

`clima cache clear` deletes every cached response and says how many it removed.

## Caching

Every response is cached under `--cache-dir` until the time in its `Expires` header. Without
one, a TTL for the endpoint group applies (for example, 1 hour for current conditions and 6 hours
for daily forecasts). The cache key is the endpoint path plus its query parameters; the API key is
never part of it. Use `--no-cache` to skip the cache.

## Library

```rust
use clima::{AccuWeatherClient, params::Days};

let client = AccuWeatherClient::builder()
    .api_key("KEY")
    .language("es-es")
    .metric(true)
    .build()?;
let forecast = client.forecasts().daily("349269", Days::Five, false).await?;
```

The handles are `client.locations()`, `current()`, `forecasts()`, `indices()`, `alarms()`,
`minutecast()`, `alerts()`, `imagery()`, `tropical()`, `lightning()` and `translations()`. Errors are typed (`Unauthorized`, `PlanLimit`, `RateLimited`, `NotFound`,
`Decode`, ...).

## Project layout

```
src/
  main.rs, cli.rs    # CLI
  client.rs          # HTTP client (HTTPS, Authorization header, gzip, cache)
  cache.rs           # file cache with Expires/TTL
  error.rs           # error type
  params.rs          # enums for path values (days, hours, ...) and lat/lon
  api/               # one module per API group
  models/            # response types
  report/            # daily Slack-style report
tests/
  fixtures/          # sample responses
  phase0.rs ... phase3.rs, cli.rs   # tests against a mock server
  live.rs            # live API tests (ignored by default)
docs/                # plan and acceptance criteria
```

## Tests

CI (`.github/workflows/ci.yml`) runs `fmt`, `clippy` and the tests on every pull request and on
pushes to `main`. To run them locally:

```sh
cargo test                                   # unit and mock-server tests
cargo fmt --check && cargo clippy --all-targets -- -D warnings
ACCUWEATHER_API_KEY=... cargo test --test live -- --ignored   # about 3 live API calls
```

## Status

| Phase | Scope | Status |
|---|---|---|
| 0 | Client, errors, cache, CLI, report | Done |
| 1 | Locations, current conditions, forecasts, translations, index metadata | Done (live test pending) |
| 2 | Location indices, alarms, MinuteCast, 10/15-day and 72/120-hour forecasts, report options | Done |
| 3 | Alerts, imagery, tropical, lightning | Done |

### Endpoint coverage

Every documented endpoint has a client method, a CLI command, and a test against a sample
response. Only the three endpoints in `tests/live.rs` have a live test, and it hasn't been run
yet; every other endpoint is **fixture-tested only**.

| API group | Endpoints | Client handle | CLI | Tests | Live test |
|---|---|---|---|---|---|
| Locations | 33 | `locations()` | `locations` | `phase1.rs`, `cli.rs` | search: pending |
| Current conditions | 4 | `current()` | `current` | `phase1.rs` | current: pending |
| Forecasts | 2 (10 ranges) | `forecasts()` | `forecast`, `report` | `phase0.rs`, `phase1.rs`, `phase2.rs` | 1-day: pending |
| Indices | 11 | `indices()` | `indices` | `phase1.rs`, `phase2.rs` | fixture-tested only |
| Alarms | 1 (4 ranges) | `alarms()` | `alarms`, `report --with-alarms` | `phase2.rs` | fixture-tested only |
| MinuteCast | 3 | `minutecast()` | `minutecast` | `phase2.rs` | fixture-tested only |
| Translations | 5 | `translations()` | `translations` | `phase1.rs`, `phase2.rs` | fixture-tested only |
| Alerts | 1 | `alerts()` | `alerts` | `phase3.rs` | fixture-tested only |
| Imagery | 1 (3 sizes) | `imagery()` | `imagery` | `phase3.rs` | fixture-tested only |
| Tropical | 11 | `tropical()` | `tropical` | `phase3.rs` | fixture-tested only |
| Lightning | 4 | `lightning()` | `lightning` | `phase3.rs` | fixture-tested only |
