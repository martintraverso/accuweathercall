# clima: AccuWeather daily forecast CLI

A small command-line tool written in **Rust** that fetches today's weather forecast from the
[AccuWeather API](https://developer.accuweather.com/) for a list of cities, grouped by country,
and prints a short summary for each one.

The output is in **Spanish** and uses emoji shortcodes such as `:soleado:` and `:nube_de_lluvia:`,
so you can paste it straight into a chat tool that renders shortcodes (for example, Slack in Spanish)
as a daily weather report.

## Features

- **Daily forecast per city.** Calls AccuWeather's `forecasts/v1/daily/1day` endpoint in metric
  units (°C) with the `es-ES` language.
- **Configurable city list.** Countries and cities come from an external JSON file, so you don't
  need to recompile to change them.
- **Local cache.** Each response is saved to `share/YYYY/MM/DD/<city-code>.json`. When you run the
  tool again on the same day, it reads the cached file instead of calling the API. This saves
  requests against AccuWeather's limited free-tier quota.
- **Icon mapping.** Turns AccuWeather icon numbers (1–44) into emoji shortcodes for day and night.
- **Async I/O.** Built on `tokio` and `reqwest`.

## Tech stack

| Crate        | Purpose                                  |
|--------------|------------------------------------------|
| `tokio`      | Async runtime                            |
| `reqwest`    | HTTP client (with JSON support)          |
| `serde`      | (De)serializing the API response and config |
| `serde_json` | JSON parsing and pretty-printing the cache |
| `chrono`     | Current date for the cache path          |

Rust edition 2021. The package name is `clima`.

## Usage

```sh
cargo build --release
./target/release/clima <ACCUWEATHER_API_KEY> <PATH_TO_CITIES_FILE>
```

Or with cargo:

```sh
cargo run -- <ACCUWEATHER_API_KEY> cities.txt
```

The tool writes the cache folder (`share/`) to the **current working directory**.

### Cities file

The cities file is a JSON array of countries. Each country has a display name, a flag (any string,
usually an emoji shortcode), and a list of cities. Each city's `code` is its AccuWeather **location
key**, which you can find with AccuWeather's Locations API.

```json
[
  {
    "name": "Uruguay",
    "flag": ":flag-uy:",
    "cities": [
      { "name": "Montevideo", "code": "<accuweather-location-key>" }
    ]
  }
]
```

`cities.txt` in this repo is only a template. Replace the `...` placeholders with real entries
before you use it.

### Example output

```
Uruguay :flag-uy:
Montevideo
<AccuWeather headline text>
Máxima: 24 C| Mínima: 15 C
Día :sol_con_nubes: (Parcialmente soleado) | Noche :luna_llena_con_cara: (Despejado)
Más información: http://www.accuweather.com/...
***************************
```

## Project layout

```
.
├── Cargo.toml     # Package manifest and dependencies
├── cities.txt     # Template for the countries/cities JSON file
└── src/main.rs    # Whole application: models, API call, cache, output, tests
```

## Tests

```sh
cargo test
```

The unit tests cover the icon mapping (`convert_icon`) and the error you get when the cities file
path is invalid (`get_list`).

## Known limitations

- Arguments are read by position and not checked. If you leave either one out, the program panics.
- If the API call fails, the program prints a generic message (usually caused by a bad API key or
  an exhausted quota) and moves on to the next city.
- The API key goes in the request URL over plain `http://`.
- Cache files are never cleaned up.
