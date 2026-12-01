//! DataForSEO v3 API client for Laravel for Rust: SERP, keyword data, backlinks, on-page and
//! DataForSEO Labs. Every task endpoint takes the JSON array of tasks DataForSEO expects.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `DATAFORSEO_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataForSeoConfig {
    /// `DATAFORSEO_LOGIN` (HTTP basic auth).
    pub login: String,
    /// `DATAFORSEO_PASSWORD`.
    pub password: String,
    /// `DATAFORSEO_BASE_URL`, default `https://api.dataforseo.com/v3`.
    pub base_url: String,
}

impl Default for DataForSeoConfig {
    fn default() -> Self {
        Self {
            login: String::new(),
            password: String::new(),
            base_url: "https://api.dataforseo.com/v3".into(),
        }
    }
}

/// Where and in which language to search. Default: United States (2840), English.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Locale {
    pub location_code: u32,
    pub language_code: String,
}

impl Default for Locale {
    fn default() -> Self {
        Self {
            location_code: 2840,
            language_code: "en".into(),
        }
    }
}

/// A failed call: a non-2xx answer or a transport failure.
#[derive(Debug)]
pub enum DataForSeoError {
    Api { status: u16, message: String },
    Http(client::Error),
}

impl fmt::Display for DataForSeoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { status, message } => {
                write!(f, "DataForSEO API error ({status}): {message}")
            }
            Self::Http(error) => write!(f, "DataForSEO request failed: {error}"),
        }
    }
}

impl std::error::Error for DataForSeoError {}

pub type Result<T> = std::result::Result<T, DataForSeoError>;

/// DataForSEO client.
#[derive(Debug, Clone, Default)]
pub struct DataForSeo {
    config: DataForSeoConfig,
}

impl DataForSeo {
    #[must_use]
    pub fn new(config: DataForSeoConfig) -> Self {
        Self { config }
    }

    fn http(&self) -> PendingRequest {
        PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .basic_auth(&self.config.login, &self.config.password)
            .accept_json()
    }

    async fn send(request: PendingRequest) -> Result<Value> {
        let response = request.send().await.map_err(DataForSeoError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let fallback = response.text();
            let message = body["status_message"]
                .as_str()
                .or_else(|| body["message"].as_str())
                .map_or_else(|| fallback.into_owned(), str::to_owned);
            return Err(DataForSeoError::Api {
                status: response.status().as_u16(),
                message,
            });
        }
        Ok(if body.is_null() { json!({}) } else { body })
    }

    /// `POST` a task array.
    ///
    /// # Errors
    ///
    /// See [`DataForSeoError`].
    pub async fn post(&self, uri: &str, tasks: Value) -> Result<Value> {
        Self::send(self.http().post(uri).json(tasks)).await
    }

    /// # Errors
    ///
    /// See [`DataForSeoError`].
    pub async fn get(&self, uri: &str) -> Result<Value> {
        Self::send(self.http().get(uri)).await
    }

    async fn task(&self, uri: &str, task: Value) -> Result<Value> {
        self.post(uri, json!([task])).await
    }

    #[must_use]
    pub fn serp(&self) -> Serp<'_> {
        Serp(self)
    }

    #[must_use]
    pub fn keywords(&self) -> Keywords<'_> {
        Keywords(self)
    }

    #[must_use]
    pub fn backlinks(&self) -> Backlinks<'_> {
        Backlinks(self)
    }

    #[must_use]
    pub fn on_page(&self) -> OnPage<'_> {
        OnPage(self)
    }

    #[must_use]
    pub fn labs(&self) -> Labs<'_> {
        Labs(self)
    }
}

/// Google SERP.
pub struct Serp<'a>(&'a DataForSeo);

#[allow(clippy::missing_errors_doc)]
impl Serp<'_> {
    pub async fn google(
        &self,
        keyword: &str,
        location_name: &str,
        language_name: &str,
    ) -> Result<Value> {
        self.0
            .task(
                "/serp/google/organic/live/regular",
                json!({ "keyword": keyword, "location_name": location_name, "language_name": language_name }),
            )
            .await
    }
    pub async fn locations(&self) -> Result<Value> {
        self.0.get("/serp/google/locations").await
    }
    pub async fn languages(&self) -> Result<Value> {
        self.0.get("/serp/google/languages").await
    }
}

/// Google Ads keyword data and Google Trends.
pub struct Keywords<'a>(&'a DataForSeo);

#[allow(clippy::missing_errors_doc)]
impl Keywords<'_> {
    async fn keywords(&self, uri: &str, keywords: &[&str], locale: &Locale) -> Result<Value> {
        self.0
            .task(
                uri,
                json!({ "keywords": keywords, "location_code": locale.location_code, "language_code": locale.language_code }),
            )
            .await
    }
    pub async fn volume(&self, keywords: &[&str], locale: &Locale) -> Result<Value> {
        self.keywords(
            "/keywords_data/google_ads/search_volume/live",
            keywords,
            locale,
        )
        .await
    }
    pub async fn for_site(&self, target: &str, locale: &Locale) -> Result<Value> {
        self.0
            .task(
                "/keywords_data/google_ads/keywords_for_site/live",
                json!({ "target": target, "location_code": locale.location_code, "language_code": locale.language_code }),
            )
            .await
    }
    pub async fn for_keywords(&self, keywords: &[&str], locale: &Locale) -> Result<Value> {
        self.keywords(
            "/keywords_data/google_ads/keywords_for_keywords/live",
            keywords,
            locale,
        )
        .await
    }
    pub async fn trends(&self, keywords: &[&str], locale: &Locale) -> Result<Value> {
        self.keywords(
            "/keywords_data/google_trends/explore/live",
            keywords,
            locale,
        )
        .await
    }
}

/// Live backlink data.
pub struct Backlinks<'a>(&'a DataForSeo);

#[allow(clippy::missing_errors_doc)]
impl Backlinks<'_> {
    pub async fn summary(&self, target: &str) -> Result<Value> {
        self.0
            .task(
                "/backlinks/summary/live",
                json!({ "target": target, "backlinks_status_type": "live" }),
            )
            .await
    }
    /// `mode`: `as_is`, `one_per_domain` or `one_per_anchor`.
    pub async fn list(&self, target: &str, mode: &str, limit: u32) -> Result<Value> {
        self.0
            .task(
                "/backlinks/backlinks/live",
                json!({ "target": target, "mode": mode, "limit": limit, "backlinks_status_type": "live" }),
            )
            .await
    }
    pub async fn referring_domains(&self, target: &str, limit: u32) -> Result<Value> {
        self.0
            .task(
                "/backlinks/referring_domains/live",
                json!({ "target": target, "limit": limit }),
            )
            .await
    }
    pub async fn anchors(&self, target: &str, limit: u32) -> Result<Value> {
        self.0
            .task(
                "/backlinks/anchors/live",
                json!({ "target": target, "limit": limit }),
            )
            .await
    }
    pub async fn index(&self) -> Result<Value> {
        self.0.get("/backlinks/index").await
    }
}

/// Instant on-page audit.
pub struct OnPage<'a>(&'a DataForSeo);

#[allow(clippy::missing_errors_doc)]
impl OnPage<'_> {
    pub async fn audit(&self, url: &str, enable_javascript: bool) -> Result<Value> {
        self.0
            .task(
                "/on_page/instant_pages",
                json!({ "url": url, "enable_javascript": enable_javascript }),
            )
            .await
    }
}

/// DataForSEO Labs (Google).
pub struct Labs<'a>(&'a DataForSeo);

#[allow(clippy::missing_errors_doc)]
impl Labs<'_> {
    fn base(locale: &Locale, limit: u32) -> Value {
        json!({ "location_code": locale.location_code, "language_code": locale.language_code, "limit": limit })
    }
    pub async fn competitors(&self, target: &str, locale: &Locale, limit: u32) -> Result<Value> {
        let mut task = Self::base(locale, limit);
        task["target"] = json!(target);
        self.0
            .task("/dataforseo_labs/google/competitors_domain/live", task)
            .await
    }
    pub async fn ranked_keywords(
        &self,
        target: &str,
        locale: &Locale,
        limit: u32,
    ) -> Result<Value> {
        let mut task = Self::base(locale, limit);
        task["target"] = json!(target);
        self.0
            .task("/dataforseo_labs/google/ranked_keywords/live", task)
            .await
    }
    /// Keywords several domains rank for together (`target1`, `target2`, ...).
    pub async fn domain_intersection(
        &self,
        targets: &[&str],
        locale: &Locale,
        limit: u32,
    ) -> Result<Value> {
        let mut task = Self::base(locale, limit);
        for (index, target) in targets.iter().enumerate() {
            task[format!("target{}", index + 1)] = json!(target);
        }
        self.0
            .task("/dataforseo_labs/google/domain_intersection/live", task)
            .await
    }
}

/// Reads `DATAFORSEO_*` env vars and registers a shared [`DataForSeo`] client.
pub struct DataForSeoServiceProvider;

impl ServiceProvider for DataForSeoServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(DataForSeoConfig {
            login: env.get("DATAFORSEO_LOGIN").unwrap_or_default(),
            password: env.get("DATAFORSEO_PASSWORD").unwrap_or_default(),
            base_url: env
                .get("DATAFORSEO_BASE_URL")
                .unwrap_or_else(|| DataForSeoConfig::default().base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<DataForSeoConfig>().clone();
        app.instance(DataForSeo::new(config));
    }
}
