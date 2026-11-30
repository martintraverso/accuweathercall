# Plan: consuming the full AccuWeather API in `clima`

Status: Phases 0 to 3 implemented; live API tests pending
Source: <https://developer.accuweather.com/documentation/overview>, read 2026-11-30.
Acceptance criteria: see [acceptance_criteria.md](acceptance_criteria.md).

## 1. Context

`clima` is a Rust CLI. Today it reads a JSON list of countries and cities, calls one AccuWeather
endpoint (`/forecasts/v1/daily/1day/{locationKey}`) for each city, caches the response under
`share/YYYY/MM/DD/<code>.json`, and prints a Spanish summary with emoji shortcodes for Slack.

The goal is to support every method AccuWeather publishes, keep the current daily report working,
and give the project a structure that can grow.

## 2. Findings from the documentation

### 2.1 Transport and authentication

- Base URL: `https://dataservice.accuweather.com`. The docs say: "Use HTTPS endpoints exclusively.
  Unsecure HTTP is not supported."
- The API key goes in the `Authorization` header. The Authentication page documents
  `Bearer <API_KEY>`, but the endpoint cURL examples show the bare key. We will confirm which one
  works with a live call.
- The docs recommend sending `Accept-Encoding: gzip`, which shrinks responses by about 83%.
- Cache responses according to the `Expires` response header.
- All endpoints are `GET` and every path has a `/v1/` segment.
- Status codes: 200, 400, 401 (bad key), 403 (plan or subscription limit), 404, 429 (rate limit),
  500.
- No numeric rate limits are published. The only allowance stated is per plan.

### 2.2 Plans

| Plan | Allowance | Notes |
|---|---|---|
| Core Free | 500 calls/day, **14-day trial** | |
| Starter ($2/mo) | 15,000/mo | Current conditions, 12h, 5-day |
| Standard ($25/mo) | 225,000/mo | Adds 5-day indices |
| Prime ($250/mo) | 1.8M/mo | 72h, 10-day, Alerts, Tropical, Imagery |
| Elite ($500/mo) | 2.4M/mo | Full suite, 120h, 15-day, 15-day indices |
| Enterprise | custom | 90-day, 240h, Lightning, Air Quality, Radar |
| MinuteCast Free | 50 calls/day | Separate product |
| Lightning Free | 50 calls/day | Separate product; North America only |

### 2.3 Endpoint catalog

Common query parameters: `language` (default `en-us`), `details` (bool), `metric` (bool,
forecasts only), `format` (default `json`), `offset` (paging in sets of 25), `alias`.

**Locations** (`/locations/v1`)
- Text search: `/search`, `/{country}/search`, `/{country}/{admin}/search`, `/cities/search`,
  `/cities/{country}/search`, `/cities/{country}/{admin}/search`, `/postalcodes/search`,
  `/postalcodes/{country}/search`, `/poi/{country}/search`, `/poi/{country}/{admin}/search`
- Autocomplete: `/autocomplete`, `/{country}/autocomplete`, `/cities/autocomplete`,
  `/cities/{country}/autocomplete`, `/poi/autocomplete`, `/poi/{country}/autocomplete`
- Geoposition (`q=lat,lon`): `/geoposition/search`, `/cities/geoposition/search`,
  `/poi/geoposition/search`
- IP address: `/cities/ipaddress?q=<ip>`
- By key: `/{locationKey}`, `/cities/neighbors/{locationKey}`
- City translation: `/cities/translate`, `/cities/{country}/translate`,
  `/cities/{country}/{admin}/translate`
- Lists: `/regions`, `/countries`, `/countries/{region}`, `/countries/{region}/{country}`,
  `/adminareas`, `/adminareas/{country}`, `/topcities/{50|100|150}`, `/topcities/regions/{region}`

**Current conditions** (`/currentconditions/v1`)
- `/{locationKey}` (accepts `getPhotos`), `/{locationKey}/historical` (past 6h),
  `/{locationKey}/historical/24`, `/topcities/{50|100|150}`

**Forecasts** (`/forecasts/v1`)
- Daily: `/daily/{1|5|7|10|15}day/{locationKey}`
- Hourly: `/hourly/{1|12|24|72|120}hour/{locationKey}`

**Indices** (`/indices/v1`)
- Daily, by location: `/daily/{N}day/{locationKey}`, `/daily/{N}day/{locationKey}/groups/{groupID}`,
  `/daily/{N}day/{locationKey}/{indexID}` (N = 1, 5, 10, 15)
- Hourly, by location: `/hourly/{N}hour/{locationKey}` and `/hourly/{N}hour/{locationKey}/{indexID}`
  (N = 1, 12, 24, 72, 120, 240, 360). There is **no** `/groups/{groupID}` path for hourly indices;
  instead a boolean query parameter `groups=true` groups related indices. 240h and 360h are locked
  to higher plans.
- Metadata: `/daily`, `/daily/{indexID}`, `/daily/groups`, `/daily/groups/{groupID}`, `/hourly`,
  `/hourly/{indexID}`

All range pages were read on 2026-11-30 (Phase 2). Daily paths are the same for every range;
hourly differs as described above.

**Alarms** (`/alarms/v1`)
- `/{1|5|10|15}day/{locationKey}`. Each alarm has `AlarmType`, `Value`, `Day`, `Night`, the last
  three as `{Metric, Imperial}`. Thresholds: rain 12.7 mm, snow 2.54 cm, ice 2.54 mm, sustained wind
  48 km/h, wind gust 64 km/h, thunderstorm probability 75%.

**Alerts** (`/alerts/v1`)
- `/{locationKey}`. The response's `Disclaimer` must be displayed.

**Imagery** (`/imagery/v1`)
- `/maps/radsat/{480x480|640x480|1024x1024}/{locationKey}`. Returns URLs for radar and satellite
  images.

**Tropical** (`/tropical/v1/gov/storms`, camelCase JSON). Basins: AL, CP, EP, NI, NP, SI, SP.
- `/active`, `/active/{basin}`, `/active/{basin}/{govId}`
- `/{year}`, `/{year}/{basin}`, `/{year}/{basin}/{govId}`
- `/statuses`, `/statuses/{basin}`
- `/{year}/{basin}/{govId}/positions`, `/positions/current`, `/forecasts`

**Translations** (`/translations/v1`)
- `/groups`, `/groups/{groupID}`, `/languages`
- `/languages/code/{languageCode}` (returns the numeric ID), `/languages/id/{languageID}`
  (returns the code). These three take no `language` parameter. Language fields: `ID`, `Name`,
  `DisplayName`, `LocalizedName`, `ISO`, `LanguageType`, `MicroSoftName`, `MicroSoftCode`,
  `TimeStamp`.

**MinuteCast**
- `/forecasts/v1/minute?q=lat,lon` (`language` defaults to `en`)
- `/forecasts/v1/minute/colors`, `/forecasts/v1/minute/colors/simple`

**Lightning** (`/lightning/v1`, camelCase or GeoJSON). Coverage: lat 20 to 55, lon -130 to -60.
- `/forecasts/geoposition?q=lat,lon`
- `/{5|15|30|60|120}min/geoposition/radius.geojson?q=…&distanceRadius=…` (max 60 miles)
- `/{5|15|30|60|120}min/geoposition/points.geojson?upperLeft=lat,lon&lowerRight=lat,lon[&offset]`
  (bounding box; GeoJSON; pages of 5000; the docs give no maximum box size)
- `/historical/geoposition/radius?q&startDate&offset&distanceRadius[&strikeType]` (pages of 5000;
  `offset` is a page index starting at 0; `pageCount` in the response is the page shown, and
  `totalCount` is the number of strikes for the whole query)

## 3. Gaps in the current implementation

| # | Gap | Where |
|---|---|---|
| G1 | Calls plain `http://`, which the API no longer supports | `src/main.rs:163` |
| G2 | Sends the key as `?apikey=` instead of the `Authorization` header | `src/main.rs:164` |
| G3 | The key is a positional CLI argument, so it ends up in shell history | `src/main.rs:82` |
| G4 | Missing arguments panic | `src/main.rs:82-83` |
| G5 | No error type. Every API failure is reported as "bad credentials" | `src/main.rs:121` |
| G6 | The cache path is hard-coded for one endpoint and ignores `Expires` | `src/main.rs:96-104` |
| G7 | Models cover only part of the daily forecast, and every field is required | `src/main.rs:24-76` |
| G8 | Only 1 of about 90 endpoints is implemented | `src/main.rs:161` |
| G9 | Everything is in one file. The network code can't be tested without the live API | `src/main.rs` |
| G10 | The `check_path` test uses `%a` (weekday) instead of `%m` and asserts nothing | `src/main.rs:228` |
| G11 | No gzip | `Cargo.toml` |

## 4. Target architecture

```
src/
  main.rs            # CLI entry point (clap derive); maps errors to exit codes
  lib.rs             # re-exports the public API
  client.rs          # AccuWeatherClient + builder (base_url, api_key, language, metric, cache)
  error.rs           # Error enum (thiserror)
  cache.rs           # file cache with TTL
  params.rs          # shared enums: Days, Hours, MapSize, Basin, LightningInterval, Language
  api/
    mod.rs
    locations.rs
    current.rs
    forecasts.rs
    indices.rs
    alarms.rs
    alerts.rs
    imagery.rs
    tropical.rs
    translations.rs
    minutecast.rs
    lightning.rs
  models/            # one module per API group
  report/
    mod.rs           # the existing daily Slack-style report
    icons.rs         # convert_icon
tests/
  fixtures/          # sample JSON responses taken from the docs
  *.rs               # wiremock-based integration tests, one file per API group
docs/
  plan.md
  acceptance_criteria.md
```

### 4.1 Client

- `AccuWeatherClient::builder().api_key(..).base_url(..).language(..).metric(..).cache(..).build()`
- The base URL defaults to `https://dataservice.accuweather.com`. Tests can override it.
- Every request sends `Authorization` and `Accept-Encoding: gzip`.
- Access is grouped by API: `client.locations()`, `client.current()`, `client.forecasts()`,
  `client.indices()`, `client.alarms()`, `client.alerts()`, `client.imagery()`,
  `client.tropical()`, `client.translations()`, `client.minutecast()`, `client.lightning()`.
- Fixed path choices become enums rather than strings. For example, `Days::{One, Five, Seven, Ten,
  Fifteen}` makes an invalid value like "3day" impossible to send.

### 4.2 Errors

`Error::{Unauthorized, PlanLimit, RateLimited, NotFound, BadRequest(String), Server(u16),
Http(reqwest::Error), Decode { endpoint, source }, Io, Config(String)}`. The API's problem-JSON
body (`Code`, `Message`) is kept wherever it is present.

### 4.3 Cache

- The cache key is the endpoint path plus the sorted query parameters. **The API key is never part
  of it.** The key is hashed to a file name under `share/cache/`.
- An entry is fresh until the response's `Expires` time. Responses without `Expires` fall back to
  a TTL for their group (for example, 1 h for current conditions and 6 h for daily forecasts).
- `--no-cache` skips reading and writing the cache. `clima cache clear` empties it.
- The daily report keeps its current files under `share/YYYY/MM/DD/<code>.json` for backwards
  compatibility.

### 4.4 Models

- Group-level serde attributes: `#[serde(rename_all = "PascalCase")]` for core weather and
  `camelCase` for Tropical and Lightning.
- Fields are `Option<T>` unless the API always sends them. Unknown fields are ignored.
- Shared types: `Measurement { value, unit, unit_type }`, `MetricImperial`, `Wind`, `Location`,
  `Area`, `GeoPosition`, `TimeZone`.

### 4.5 CLI

```
clima [--api-key KEY | env ACCUWEATHER_API_KEY] [--language es-es] [--metric] [--no-cache] [--json]
  report <cities.json>                      # existing behaviour (default output unchanged)
  locations search|autocomplete|geo|ip|get|neighbors|translate|regions|countries|adminareas|topcities
  current get|historical|topcities
  forecast daily --days N <key> | hourly --hours N <key>
  indices daily|hourly|meta ...
  alarms --days N <key>
  alerts <key>
  imagery --size 640x480 <key>
  tropical active|storms|statuses|positions|forecasts ...
  translations groups|group|languages
  minutecast <lat,lon> | colors [--simple]
  lightning forecast|recent|bbox|historical ...
  cache clear
```

Every subcommand except `report` prints pretty JSON by default.

## 5. Phases

### Phase 0: Foundation and fixes (no new endpoints)
1. Add the dependencies: `clap` (derive), `thiserror`, `reqwest` with the `gzip` feature, and
   `wiremock` plus `tokio` test utilities for dev.
2. Create `lib.rs`, `client.rs`, `error.rs`, `cache.rs`, `params.rs`, and `report/`.
3. Switch to HTTPS and the `Authorization` header (G1, G2). Confirm the `Bearer` format with a
   live call.
4. Read the key from `--api-key` or `ACCUWEATHER_API_KEY` (G3) and validate arguments (G4).
5. Add the `Error` enum and its messages (G5).
6. Add the generic cache with `Expires` support (G6), keeping the legacy report cache path.
7. Move the existing report into `report/` and run it as `clima report`.
8. Fix the `check_path` test (G10). Add `cities.example.json` as valid JSON.

### Phase 1: Endpoints available on free and Starter plans
1. Locations: all search, autocomplete, geoposition, IP, key lookup, neighbors, translation, and
   list endpoints.
2. Current conditions: by key, historical 6h and 24h, top cities.
3. Forecasts: daily 1/5/7 days and hourly 1/12/24 hours, with the full models.
4. Translations: groups, group by ID, languages.
5. Index metadata.

### Phase 2: Other standard endpoints
1. Indices for each location (daily and hourly; all, by group, by ID).
2. Alarms for 1/5/10/15 days.
3. MinuteCast forecast and color scales.
4. Daily 10/15-day and hourly 72/120-hour forecasts (these need a higher plan).
5. Report options: `--with-current` and `--with-alarms`.

### Phase 3: Premium endpoints
1. Alerts, showing the disclaimer.
2. Imagery maps.
3. Tropical: active storms, storms, statuses, positions, forecasts.
4. Lightning: forecast, recent strikes in a radius, bounding box, historical (paginated).

## 6. Testing strategy

- **Unit tests:** paths are built correctly for each enum value, query parameters are serialized
  correctly, the cache key never contains the API key, and icon mapping still works.
- **Integration tests:** `wiremock` serves the fixtures from `tests/fixtures/`. Each endpoint has
  at least one success test that deserializes the fixture.
- **Error tests:** 401, 403, 404, 429, and 500, plus a malformed body, each map to the right
  `Error` variant.
- **Live smoke tests:** `#[ignore]` tests that run only when `ACCUWEATHER_API_KEY` is set, run with
  `cargo test -- --ignored`.
- **CI quality gate:** `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`.

## 7. Risks and open questions

| Risk or question | Mitigation |
|---|---|
| Is the auth header `Bearer KEY` or the bare key? | Live check in Phase 0. Make the format configurable if it's still unclear. |
| Which plan is the user's key on? | It decides which phases can be tested live. Everything else is tested against fixtures. |
| The free tier is a 14-day trial with 500 calls/day | Cache aggressively. Keep live tests opt-in and minimal. |
| Schema pages (`~schemas`) were not read, so some field types are inferred from examples | Keep fields optional and keep unknown fields in `extra`. |
| Responses may contain fields not documented | Use `Option`, ignore unknown fields, and keep the fixtures up to date. |
