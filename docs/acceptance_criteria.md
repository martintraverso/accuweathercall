# Acceptance criteria

This file goes with [plan.md](plan.md). Each criterion has an ID (`AC-<area>-<n>`) so issues, PRs,
and tests can refer to it. A phase is done when all of its criteria pass and the general criteria
still pass.

"Fixture test" means an integration test that runs against a `wiremock` server serving a sample
response from `tests/fixtures/`. "Live test" means an `#[ignore]` test that runs only when
`ACCUWEATHER_API_KEY` is set.

---

## General (every phase)

- **AC-GEN-1:** `cargo build`, `cargo test`, `cargo fmt --check`, and `cargo clippy -- -D warnings`
  all pass.
- **AC-GEN-2:** Every implemented endpoint has a typed method on the client, a CLI subcommand, and
  at least one fixture test that deserializes its response.
- **AC-GEN-3:** No source file, log line, cache file name, or cache file content contains the API
  key.
- **AC-GEN-4:** The README documents every new subcommand, with an example and the AccuWeather plan
  it needs.
- **AC-GEN-5:** No `unwrap()` or `expect()` on network, file, or parsing results in non-test code.
- **AC-GEN-6:** If a phase changes an endpoint path or behaviour from what `plan.md` says (for
  example, after reading a doc page that wasn't read before), `plan.md` is updated in the same PR.

---

## Phase 0: Foundation and fixes

### Transport and authentication
- **AC-P0-1:** All requests go to `https://dataservice.accuweather.com`. The string `http://` does
  not appear in the request code.
- **AC-P0-2:** The API key is sent only in the `Authorization` header, never as an `apikey` query
  parameter. A fixture test checks the header and that the query parameter is absent.
- **AC-P0-3:** The header format (`Bearer <key>` or the bare key) has been checked against the live
  API, and the result is recorded in `plan.md`.
- **AC-P0-4:** Every request sends `Accept-Encoding: gzip`, and gzip responses are decompressed
  correctly (fixture test with a gzip body).
- **AC-P0-5:** Tests can override the base URL through the client builder.

### Configuration and CLI
- **AC-P0-6:** The API key comes from `--api-key` or, if that is missing, the
  `ACCUWEATHER_API_KEY` environment variable. If neither is set, the program prints a clear error
  and exits with a non-zero code. It doesn't panic.
- **AC-P0-7:** `clima --help` and `clima <subcommand> --help` list every option.
- **AC-P0-8:** `--language` (default `es-es` for `report`, `en-us` otherwise), `--metric`,
  `--no-cache`, and `--json` are global options.

### Errors
- **AC-P0-9:** Each case produces its own error variant and a human-readable message:
  - 401 → `Unauthorized` ("API key invalid or missing")
  - 403 → `PlanLimit` ("endpoint not included in your plan or limit reached")
  - 404 → `NotFound`
  - 429 → `RateLimited`
  - 5xx → `Server(status)`
  - a malformed body → `Decode` (names the endpoint)
- **AC-P0-10:** When the error body has the API's `Code` and `Message`, the error message includes
  them.
- **AC-P0-11:** The process exits with code 0 on success and a non-zero code on error.

### Cache
- **AC-P0-12:** A second identical request made before the response's `Expires` time doesn't reach
  the server. The test counts mock hits: exactly 1.
- **AC-P0-13:** Once `Expires` has passed, the request goes to the server again.
- **AC-P0-14:** When a response has no `Expires`, the TTL for its group applies.
- **AC-P0-15:** Two requests that differ only in query parameters (for example, `language`) are
  cached separately.
- **AC-P0-16:** The cache key never includes the API key: changing the key doesn't change the
  cache key.
- **AC-P0-17:** `--no-cache` makes every call reach the server and writes nothing to the cache.
- **AC-P0-18:** `clima cache clear` deletes the cache and reports how many entries it removed.
- **AC-P0-19:** A corrupt cache file is treated as a miss and replaced. It doesn't cause a panic.

### Report (backwards compatibility)
- **AC-P0-20:** `clima report <cities.json>` prints, for each city, the same output as the program
  did before the refactor: the headline, `Máxima`/`Mínima`, `Día`/`Noche` with emoji shortcodes,
  `Más información`, and the separator. A snapshot test checks this against a fixture.
- **AC-P0-21:** The report still reads and writes `share/YYYY/MM/DD/<code>.json`, and a file
  written by the old version is read without calling the API.
- **AC-P0-22:** If one city fails, the report prints an error line for that city with the actual
  reason and goes on to the next city.
- **AC-P0-23:** A cities file that doesn't exist or isn't valid JSON produces a clear error and a
  non-zero exit code, not a panic.

### Housekeeping
- **AC-P0-24:** The `check_path` test is fixed. It uses `%m` and checks the result.
- **AC-P0-25:** The repo has a `cities.example.json` that is valid JSON and parses into
  `Vec<Country>` in a test.
- **AC-P0-26:** The code follows the module layout in `plan.md` §4. `main.rs` contains only CLI
  wiring.

---

## Phase 1: Endpoints available on free and Starter plans

### Locations
- **AC-P1-LOC-1:** Text search supports all 10 path variants: generic, by country, by country and
  admin area, cities, postal codes, and POI. Each one builds the documented path and requires `q`.
- **AC-P1-LOC-2:** All 6 autocomplete variants are implemented and return `LocationBase[]`.
- **AC-P1-LOC-3:** All 3 geoposition variants take `lat,lon`, check that `lat` is between -90 and
  90 and `lon` between -180 and 180, and support `topLevel`. The `cities` and `poi` variants
  deserialize a single object; the generic variant deserializes an array.
- **AC-P1-LOC-4:** IP address lookup returns a single `Location`.
- **AC-P1-LOC-5:** `get` (by key) and `neighbors` (by key) are implemented.
- **AC-P1-LOC-6:** All 3 city translation variants are implemented.
- **AC-P1-LOC-7:** The list endpoints are implemented: regions, countries (3 variants), admin areas
  (2 variants), top cities 50/100/150, and top cities by region.
- **AC-P1-LOC-8:** `offset` paging and the `alias` and `details` options are passed through when
  given.
- **AC-P1-LOC-9:** `clima locations search "Montevideo"` prints each match's `Key`,
  `LocalizedName`, `AdministrativeArea`, and `Country`, so a user can fill in `cities.json`.

### Current conditions
- **AC-P1-CUR-1:** `current get <key>` returns the current conditions, with `details` and
  `getPhotos` supported.
- **AC-P1-CUR-2:** `historical` (6h) and `historical/24` are implemented and return arrays.
- **AC-P1-CUR-3:** `topcities` only accepts 50, 100, or 150. It is an enum, so other values can't
  be passed.

### Forecasts (free/Starter ranges)
- **AC-P1-FC-1:** Daily forecasts for 1, 5, and 7 days are implemented, and the `Days` enum covers
  1/5/7/10/15.
- **AC-P1-FC-2:** Hourly forecasts for 1, 12, and 24 hours are implemented, and the `Hours` enum
  covers 1/12/24/72/120.
- **AC-P1-FC-3:** `metric` and `details` are passed through. A test with `details=true` fixtures
  deserializes the full model (Sun, Moon, AirAndPollen, RealFeel, precipitation probabilities).
- **AC-P1-FC-4:** The report uses the new forecast module. There is no duplicated forecast model
  left.

### Translations and index metadata
- **AC-P1-TR-1:** `translations groups`, `translations group <id>`, and `translations languages`
  are implemented.
- **AC-P1-IDX-1:** The index metadata endpoints are implemented: daily, daily by ID, daily groups,
  a daily group by ID, hourly, and hourly by ID.

### Live
- **AC-P1-LIVE-1:** With a valid key, the live tests for location search, current conditions, and
  the 1-day forecast pass.

---

## Phase 2: Other standard endpoints

### Indices
- **AC-P2-IDX-1:** Daily indices for a location are implemented for 1/5/10/15 days in all three
  forms (all, by group, by index ID).
- **AC-P2-IDX-2:** Hourly indices for a location are implemented for 1/12/24/72/120/240/360 hours:
  all, by index ID, and grouped (`groups=true`). The paths have been checked against the docs
  pages, and `plan.md` is updated. (The docs have no hourly `/groups/{id}` path, so a group ID
  for hourly indices is rejected before any request.)
- **AC-P2-IDX-3:** An `Index` has `value` between 0 and 10 and `category_value` between 1 and 5,
  and both deserialize correctly.

### Alarms
- **AC-P2-ALM-1:** Alarms are implemented for 1/5/10/15 days and return `DailyAlarm[]` with the
  alarm type and day and night values.
- **AC-P2-ALM-2:** An empty alarm list prints "no alarms", not an error.

### MinuteCast
- **AC-P2-MC-1:** `minutecast <lat,lon>` calls `/forecasts/v1/minute` and uses `en` as the default
  language, as the API does.
- **AC-P2-MC-2:** `minutecast colors` and `minutecast colors --simple` are implemented.
- **AC-P2-MC-3:** The output includes the summary phrase and each summary interval's
  `StartMinute`, `EndMinute`, and phrase.

### Extended forecasts
- **AC-P2-FC-1:** Daily forecasts for 10 and 15 days and hourly forecasts for 72 and 120 hours are
  implemented.
- **AC-P2-FC-2:** If the user's plan returns 403, the CLI says which plan the endpoint needs.

### Report options
- **AC-P2-RPT-1:** `report --with-current` adds the current temperature and conditions line to
  each city.
- **AC-P2-RPT-2:** `report --with-alarms` adds any alarms for the day to each city.
- **AC-P2-RPT-3:** Without these options, the report output is the same as in AC-P0-20.

---

## Phase 3: Premium endpoints

### Alerts
- **AC-P3-ALR-1:** `alerts <key>` returns the government alerts with their category, priority,
  areas (with start and end times), and color.
- **AC-P3-ALR-2:** The `Disclaimer` field is always printed when it is present. A test checks this.
- **AC-P3-ALR-3:** No alerts prints "no active alerts".

### Imagery
- **AC-P3-IMG-1:** Imagery maps work for all 3 sizes (`480x480`, `640x480`, `1024x1024`), chosen
  through an enum.
- **AC-P3-IMG-2:** The output lists the radar and satellite image URLs with their dates. A missing
  radar is handled without an error, since the docs say radar isn't available for every location.

### Tropical
- **AC-P3-TRP-1:** All 11 tropical endpoints are implemented: active (3), storms (3), statuses (2),
  positions, current position, and forecasts.
- **AC-P3-TRP-2:** `Basin` is an enum (AL, CP, EP, NI, NP, SI, SP).
- **AC-P3-TRP-3:** The models use camelCase. The positions and forecasts options
  (`includeLandmarks`, `radiiGeometry`, `windowGeometry`) are supported.

### Lightning
- **AC-P3-LTN-1:** `lightning forecast <lat,lon>` is implemented. Coordinates outside the coverage
  area (lat 20 to 55, lon -130 to -60) are rejected before any request is made.
- **AC-P3-LTN-2:** `lightning recent` supports intervals of 5/15/30/60/120 minutes (an enum) and
  `distanceRadius` (1 to 60 miles, checked), and parses the GeoJSON.
- **AC-P3-LTN-3:** The bounding box endpoint is implemented after its doc page has been read, and
  `plan.md` is updated.
- **AC-P3-LTN-4:** `lightning historical` requires `startDate` (ISO 8601) and `distanceRadius`,
  supports `strikeType` (`ic` or `cg`), and with `--all-pages` follows `offset` pages of 5000
  (`offset` is a page index: 0, 1, 2, ...) until `totalCount` strikes have been fetched or a page
  is empty. (The docs define `pageCount` as the page shown, not the number of pages, so it can't
  be the stop condition.)

---

## Definition of done (for the whole plan)

- **AC-DONE-1:** Every endpoint listed in `plan.md` §2.3 has a matching client method, CLI
  subcommand, and fixture test. A coverage table in the README shows this.
- **AC-DONE-2:** All criteria for Phases 0 to 3 pass.
- **AC-DONE-3:** Live tests have passed for every endpoint the user's plan includes. Endpoints it
  doesn't include are marked "fixture-tested only" in the README.
