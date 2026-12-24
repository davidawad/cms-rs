# cms-rs

Read Medicare spending, use and opioid prescribing by state or county from data.cms.gov in Rust with no API key.

![Medicare use decoded from an invented response](docs/showcase/showcase.png)

*Real output on invented sample data; more in [docs/showcase.md](docs/showcase.md).*

A small blocking Rust client for the keyless CMS `data.cms.gov` data-api v1, covering Medicare Geographic Variation and Part D opioid prescribing rates by geography.

## Install

```toml
[dependencies]
cms = { git = "https://github.com/davidawad/cms-rs", tag = "v0.1.0" }
```

## Usage

See [`examples/basic.rs`](examples/basic.rs).

```rust,no_run
use cms::{Client, Level};

let client = Client::default();
let row = client.geographic_variation(Level::County, "36061")?;
if let Some(row) = row {
    println!("{:?}", row.number("TOT_MDCR_PYMT_PC"));
}
# Ok::<(), cms::Error>(())
```

## Auth

None. The API is keyless. There is no cache: each call is one live request, retried with jitter on 429, 5xx and transport errors.

## Endpoints covered

| Call | Dataset | Filters |
|---|---|---|
| `geographic_variation(level, code)` | Medicare Geographic Variation, by National, State & County (`6219697b-8f6c-4164-bed4-cd9317c58ebc`) | `BENE_GEO_LVL`, `BENE_GEO_CD`, `BENE_AGE_LVL=All`, newest `YEAR` |
| `opioid_prescribing(level, code)` | Medicare Part D Opioid Prescribing Rates, by Geography (`94d00f36-73ce-4520-9b3f-83cd3cded25c`) | `Prscrbr_Geo_Lvl`, `Prscrbr_Geo_Cd`, `Breakout_Type=Totals`, newest `Year` |
| `rows(&Query)` | any data-api dataset | caller-supplied `filter[...]`, `sort[...]`, `column`, `size` |

County codes are 5-digit FIPS; state codes are 2-digit FIPS.

## Terms

| Item | Position | Source |
|---|---|---|
| Automated access | Permitted; the data-api is a public, keyless API | <https://data.cms.gov/> |
| Redistribution | CMS data are U.S. federal public data; CMS asks that data not be altered while implying CMS endorsement | <https://www.cms.gov/about-cms/agency-information/aboutwebsite/cms-web-policies> |
| Attribution | Cite Centers for Medicare & Medicaid Services, dataset name and year | <https://data.cms.gov/> |
| Rate limits | None published; the client retries 429 and 5xx with jitter | <https://data.cms.gov/> |

Tests use a synthetic fixture with the upstream layout. `cargo test -- --ignored` runs one live check.

## Related crates

No crate on crates.io covers data.cms.gov. [`hpt-parser`](https://crates.io/crates/hpt-parser) reads the separate hospital price files that CMS requires. Checked on crates.io 2026-12-24.

## License

GPL-3.0-or-later; see [LICENSE](LICENSE). Unofficial client, not affiliated with or endorsed by the Centers for Medicare & Medicaid Services.
