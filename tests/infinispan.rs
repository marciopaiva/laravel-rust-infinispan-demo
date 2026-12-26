//! Functional tests of the Infinispan cache and session drivers.
//!
//! They need the Infinispan server and the PostgreSQL database that `.env`
//! points to. Each test uses its own cache prefix, so they can run in parallel.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use app::models::User;
use laravel::cache;
use laravel::model::create;
use laravel::testing::prelude::*;

const KEY: &str = "base64:AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8=";

/// An application that keeps its cache and sessions in Infinispan.
fn on_infinispan() -> Application {
    instance(&unique_prefix())
}

fn unique_prefix() -> String {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos();
    format!("test-{now}-{}-", NEXT.fetch_add(1, Ordering::Relaxed))
}

/// One server of the application. Two with the same prefix share their cache.
fn instance(prefix: &str) -> Application {
    app::testing::configure()
        .with_envs([
            ("APP_KEY", KEY),
            ("CACHE_STORE", "infinispan"),
            ("SESSION_DRIVER", "infinispan"),
            ("CACHE_PREFIX", prefix),
        ])
        .create()
}

#[laravel::test(app = on_infinispan)]
async fn the_cache_is_shared_and_the_session_is_not(app: Application) {
    let first = app.get("/demo/visits").await;
    first.assert_json(json!({ "everyone": 1, "you": 1 }));

    app.get("/demo/visits")
        .with_cookies_from(&first)
        .await
        .assert_json(json!({ "everyone": 2, "you": 2 }));

    app.get("/demo/visits")
        .await
        .assert_json(json!({ "everyone": 3, "you": 1 }));
}

#[laravel::test]
async fn two_servers_share_the_cache_and_the_session() {
    let prefix = unique_prefix();
    let (one, two) = (instance(&prefix), instance(&prefix));

    let first = one.get("/demo/visits").await;
    first.assert_json(json!({ "everyone": 1, "you": 1 }));

    two.get("/demo/visits")
        .with_cookies_from(&first)
        .await
        .assert_json(json!({ "everyone": 2, "you": 2 }));
}

#[laravel::test(app = on_infinispan)]
async fn only_one_request_builds_the_report(app: Application) {
    let (a, b, c) = tokio::join!(
        async { app.get("/demo/report").await },
        async { app.get("/demo/report").await },
        async { app.get("/demo/report").await },
    );

    for response in [a, b, c] {
        response.assert_ok().assert_json(json!({ "report": 1 }));
    }
}

#[laravel::test(app = on_infinispan)]
async fn the_rate_limit_stops_the_sixth_request(app: Application) {
    for _ in 0..5 {
        app.get("/demo/limited").await.assert_ok();
    }

    app.get("/demo/limited").await.assert_status(429);
}

#[laravel::test(app = on_infinispan)]
async fn a_user_logs_in_and_out(app: Application) -> laravel::Result<()> {
    create!(User {
        name: "Ada",
        email: "ada@example.com",
        password: "password",
    })
    .await?;

    app.get("/demo/me").await.assert_redirect_to("/demo/login");

    let login = app
        .post("/demo/login")
        .form([("email", "ada@example.com"), ("password", "password")])
        .await;
    login.assert_redirect_to("/demo/me");

    app.get("/demo/me")
        .with_cookies_from(&login)
        .await
        .assert_json(json!({ "email": "ada@example.com" }));

    app.post("/demo/logout").with_cookies_from(&login).await;

    // The old cookie no longer opens a session
    app.get("/demo/me")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/demo/login");

    Ok(())
}

#[laravel::test(app = on_infinispan)]
async fn values_expire_on_the_server() -> laravel::Result<()> {
    cache::put("short", "lived", 1.second()).await?;
    assert_eq!(cache::get::<String>("short").await?.as_deref(), Some("lived"));

    tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
    assert_eq!(cache::get::<String>("short").await?, None);

    Ok(())
}
