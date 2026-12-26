//! Small endpoints that use every feature the Infinispan drivers provide.

use laravel::auth::Auth;
use laravel::cache;
use laravel::hash::Password;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::User;

/// A counter all visitors share, in the cache, and one for this visitor, in the session.
pub async fn visits(session: Session) -> laravel::Result<Json<Value>> {
    let everyone = cache::increment_or_add("visits", 1, 1.hour()).await?;
    let you = session.get::<i64>("visits").unwrap_or(0) + 1;
    session.put("visits", you);

    Ok(Json(json!({ "everyone": everyone, "you": you })))
}

/// A slow report, cached for a minute. The lock lets only one request build it at a time.
pub async fn report() -> laravel::Result<Json<Value>> {
    let number: i64 = cache::lock("report", 10.seconds())?
        .block(5.seconds())
        .get(async || {
            cache::remember("report", 1.minute(), async || {
                tokio::time::sleep(std::time::Duration::from_millis(300)).await;
                cache::increment_or_add("reports-built", 1, 1.hour()).await
            })
            .await
        })
        .await?;

    Ok(Json(json!({ "report": number })))
}

/// Allows five requests a minute; see `src/routes/web.rs`.
pub async fn limited() -> &'static str {
    "ok"
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> &'static str {
    "POST email and password to /demo/login"
}

pub async fn login(auth: Auth<User>, form: Valid<Login>) -> laravel::Result<Redirect> {
    auth.attempt(&form.email, &form.password).await?;

    Ok(Redirect::to("/demo/me"))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Redirect> {
    auth.logout().await?;

    Ok(Redirect::to("/demo/login"))
}

pub async fn me(user: Authenticated<User>) -> Json<Value> {
    Json(json!({ "email": user.email }))
}
