# census-rs

Read the American Community Survey and Business Dynamics Statistics from the US Census Bureau in Rust, with margins of error kept.

![Population decoded from an invented survey response](docs/showcase/acs_showcase.png)

*Real output on invented sample data; more in [docs/showcase.md](docs/showcase.md).*

## Install

```toml
[dependencies]
census = { git = "https://github.com/davidawad/census-rs", tag = "v0.1.0" }
```

## American Community Survey: `census::acs`

`census-rs` provides blocking clients and parsers for the Census Data API and the keyless Census Reporter ACS mirror.

### Usage

The same flow is compiled from [`examples/acs_basic.rs`](examples/acs_basic.rs). Census Reporter needs no key and serves only its newest 5-year release, which `Reporter::latest` asks for. Set `CENSUS_API_KEY` only when using the Census Data API client.

```rust,no_run
use census::acs::Reporter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let reporter = Reporter::latest()?;
    let (body, source_url) = reporter.fetch(&["B01003"], &["04000US06"])?;
    println!("{} bytes from {source_url}", body.len());
    Ok(())
}
```

`ApiKey` is optional at the product level: it is required only for `Client` and is supplied by the caller from `CENSUS_API_KEY` in the example.

### Coverage

| Upstream endpoint or file | Supported access |
| --- | --- |
| Census Data API ACS | Caller-built year/dataset/geography queries and array-table parsing |
| Census Reporter ACS 5-year | Keyless table/geography retrieval |
| ACS responses | Stable estimate and margin-of-error maps with missing-value handling |

### Census terms

Terms reviewed 2026-11-26: [Census API Terms of Service](https://www.census.gov/data/developers/about/terms-of-service.html) and [Census Reporter data documentation](https://censusreporter.org/data/).

| Question | Terms summary |
| --- | --- |
| Automated access allowed? | Yes, for services that search, display, analyze, retrieve, or view Census data; the Bureau may limit or block excessive or circumventing use. |
| Redistribution of data | Use and derived services are allowed, but do not combine or publish the data in a way that identifies a person, household, business, or other entity. |
| Attribution required? | Display: “This product uses the Census Bureau Data API but is not endorsed or certified by the Census Bureau,” and do not imply endorsement. |
| Rate limits | The terms reserve access, call, and use limits rather than promising a fixed quota; honor responses and current service guidance. |

## Business Dynamics Statistics: `census::bds`

A blocking Rust client for the U.S. Census Bureau Business Dynamics Statistics (BDS) timeseries API: establishment birth and death rates and job creation and destruction rates for the US, states and counties.

### Usage

```rust
use census::bds::{Client, Geography};

let client = Client::new(std::env::var("CENSUS_API_KEY").ok(), None)?;
let o = client.newest(&Geography::County("10".into(), "003".into()))?;
println!("{}: {:?}", o.year, o.get("JOB_CREATION_RATE"));
```

A runnable version is `examples/bds_basic.rs`.

### Auth

`api.census.gov` now redirects calls without a `key` to its missing-key page (observed 2026-11-23, including ACS). The client reports that as `credential_required`; pass the key from the caller (`CENSUS_API_KEY`). Keys are free at <https://api.census.gov/data/key_signup.html>. The key is never included in errors or in `Observation::url`.

### Endpoints covered

`GET https://api.census.gov/data/timeseries/bds` with `get=NAME,YEAR,<measures>`, `for=us|state|county`, `NAICS=00` (all sectors). Measures: `ESTABS_ENTRY_RATE`, `ESTABS_EXIT_RATE`, `JOB_CREATION_RATE`, `JOB_DESTRUCTION_RATE`, `NET_JOB_CREATION_RATE`, `ESTAB`. `Client::newest` returns the newest year with published values.

### Access order and cache

Live API first, with jittered retry on 429, 5xx and transport errors. A response cache (caller-supplied directory, entries at most 7 days old, directory capped at 8 MiB) is read only when the live call fails; `Observation::source` says `api` or `cache`. No bulk files are downloaded.

### Terms

| Item | Terms |
| --- | --- |
| Automated access | Permitted with an API key ([Census API terms](https://www.census.gov/data/developers/about/terms-of-service.html)) |
| Redistribution | BDS is a federal statistical product; public domain, no restriction |
| Attribution | "This product uses the Census Bureau Data API but is not endorsed or certified by the Census Bureau." |
| Rate limits | 500 queries per day per IP without a key historically; none published with a key |

## Related crates

[`bamcensus-acs`](https://crates.io/crates/bamcensus-acs) runs batches of ACS queries across many places, and [`ucgeocoder`](https://crates.io/crates/ucgeocoder) covers the Census geocoder. This crate is a small blocking client for one place at a time, with a keyless ACS route and business dynamics. Checked on crates.io 2026-12-24.

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). Unofficial client, not affiliated with or endorsed by the Census Bureau or Census Reporter.
