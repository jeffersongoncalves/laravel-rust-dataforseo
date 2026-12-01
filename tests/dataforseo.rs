use laravel::Application;
use laravel::config::Env;
use laravel::http::client;
use laravel_rust_dataforseo::{
    DataForSeo, DataForSeoConfig, DataForSeoError, DataForSeoServiceProvider, Locale,
};
use serde_json::{Value, json};

fn client() -> DataForSeo {
    DataForSeo::new(DataForSeoConfig {
        login: "me".into(),
        password: "pw".into(),
        ..DataForSeoConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn posts_task_arrays_with_basic_auth() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "status_code": 20000, "tasks": [] }));
            let locale = Locale {
                location_code: 2076,
                language_code: "pt".into(),
            };

            client()
                .labs()
                .domain_intersection(&["a.com", "b.com"], &locale, 10)
                .await
                .unwrap();

            let sent = http.sent();
            let request = &sent[0];
            assert_eq!(
                request.url(),
                "https://api.dataforseo.com/v3/dataforseo_labs/google/domain_intersection/live"
            );
            assert_eq!(request.header("authorization"), Some("Basic bWU6cHc="));
            let body: Value = request.json().unwrap();
            assert_eq!(
                body,
                json!([{
                    "target1": "a.com", "target2": "b.com",
                    "location_code": 2076, "language_code": "pt", "limit": 10,
                }])
            );
        })
        .await;
}

#[tokio::test]
async fn errors_use_status_message() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(401)
                    .json(json!({ "status_message": "Auth failed" })),
            );
            let Err(DataForSeoError::Api { status, message }) = client().serp().locations().await
            else {
                panic!("expected an API error");
            };
            assert_eq!((status, message.as_str()), (401, "Auth failed"));
        })
        .await;
}

#[tokio::test]
async fn provider_registers_the_client() {
    let mut env = Env::default();
    env.set(vec![(
        "DATAFORSEO_BASE_URL".into(),
        "http://d4s.test/v3".into(),
    )]);
    let app = Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(DataForSeoServiceProvider);
        })
        .create();
    app.scope(async || {
        let http = client::fake();
        let d4s = laravel::container::resolve::<DataForSeo>().await.unwrap();
        d4s.backlinks().index().await.unwrap();
        http.assert_sent(|r| r.url() == "http://d4s.test/v3/backlinks/index");
    })
    .await;
}
