# Changelog

## 0.4.0

### Changed (breaking)

- Dates and times are `jiff` types instead of `chrono` ones, because `chrono` is no longer
  maintained (RUSTSEC-2026-0543). `start_date`/`end_date` and `DateStep::date` are
  `jiff::civil::Date`; `start_hour`/`end_hour` and `TimeStep::datetime` are
  `jiff::civil::DateTime`. Build them with `jiff::civil::date(2030, 1, 1)` and
  `date(2030, 1, 1).at(6, 0, 0, 0)`.
- `TimeStep::datetime` prints as `2030-01-01T06:00:00`, with a `T` where `chrono` put a space.
  Serialized output is unchanged.
- `TimeStep::default()` and `DateStep::default()` hold year 0000 instead of 1970.

## 0.3.0

### Changed (breaking)

- `reqwest` 0.13: TLS is provided by rustls with aws-lc-rs instead of OpenSSL, so the client no
  longer needs OpenSSL at build or run time. Building it needs cmake and a C compiler.
- Minimum supported Rust version is 1.85.

## 0.2.0

The crate is now a workspace: `open-meteo-core` holds request building and response parsing
with no I/O (`no_std` + `alloc`), and `open-meteo-rs` is the `reqwest` client on top of it.

### Added

- Every public Open-Meteo endpoint: historical forecast, previous runs, ensemble, seasonal,
  climate, marine, satellite radiation, flood, elevation and geocoding lookup by id.
- A blocking client behind the `blocking` feature.
- `Client::send` to reach any endpoint with any `Request` implementation.
- `Endpoints` to override base URLs, for the commercial API or self-hosted instances.
- `start_hour`/`end_hour` and `past_hours`/`forecast_hours` on forecast options,
  `country_code` on geocoding search.

### Changed (breaking)

- Methods return typed errors (`open_meteo_rs::Error`) instead of `Box<dyn Error>`.
- Result records use `BTreeMap` instead of `HashMap`. `ForecastResultHourly` and friends are
  now aliases of the shared `TimeStep`, `DateStep` and `Measurement` types.
- `Client` exposes `endpoints: Endpoints` instead of one field and builder per host.
- `forecast::Options::models` is a `Vec<Model>` instead of `Option<Vec<Model>>`.
- The `current` block gets the time zone offset applied like every other section. It used to
  be reported in UTC while hourly data was local.
- `forecast::Options::as_params`, `unix_time_to_naive_datetime` and `extract_times` are no
  longer public.
- `tokio` is no longer a dependency of the library.
