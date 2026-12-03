![Laravel Rust DataForSEO](banners/laravel-rust-dataforseo.png)

# Laravel Rust DataForSEO

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-dataforseo?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-dataforseo/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-dataforseo/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-dataforseo/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-dataforseo?style=flat-square)](LICENSE.md)

[DataForSEO](https://dataforseo.com) v3 API client for [Laravel for Rust](https://laravel.com/rust): Google SERP, Google Ads keyword data and Trends, backlinks, instant on-page audits and DataForSEO Labs. Built on the framework's HTTP client — `laravel::http::client::fake()` works in your tests.

Rust port of [jeffersongoncalves/laravel-dataforseo](https://github.com/jeffersongoncalves/laravel-dataforseo).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-dataforseo = { git = "https://github.com/jeffersongoncalves/laravel-rust-dataforseo" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_dataforseo::DataForSeoServiceProvider);
    })
```

## Configuration

| Env | Default |
|---|---|
| `DATAFORSEO_LOGIN` | — (HTTP basic auth) |
| `DATAFORSEO_PASSWORD` | — |
| `DATAFORSEO_BASE_URL` | `https://api.dataforseo.com/v3` |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_dataforseo::{DataForSeo, DataForSeoError, Locale};
use serde_json::json;

async fn seo(d4s: Inject<DataForSeo>) -> Result<(), DataForSeoError> {
    let us = Locale::default(); // 2840 / en
    let br = Locale { location_code: 2076, language_code: "pt".into() };

    d4s.serp().google("rust web framework", "United States", "English").await?;
    d4s.keywords().volume(&["rust", "laravel"], &br).await?;
    d4s.keywords().for_site("example.com", &us).await?;
    d4s.backlinks().summary("example.com").await?;
    d4s.backlinks().list("example.com", "one_per_domain", 100).await?;
    d4s.on_page().audit("https://example.com", true).await?;
    d4s.labs().competitors("example.com", &us, 20).await?;
    d4s.labs().domain_intersection(&["a.com", "b.com"], &us, 50).await?;

    // Anything else: a raw task array
    d4s.post("/serp/bing/organic/live/regular", json!([{ "keyword": "rust" }])).await?;
    Ok(())
}
```

Every call returns `serde_json::Value`. `DataForSeoError` is `Api { status, message }` (from `status_message`) or `Http`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
