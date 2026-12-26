use laravel::auth::Authenticate;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{demo, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/demo/visits", demo::visits);
    route.get("/demo/report", demo::report);
    route
        .get("/demo/limited", demo::limited)
        .middleware(Throttle::per_minute(5).bucket("demo"));
    route.get("/demo/login", demo::show_login);
    route.post("/demo/login", demo::login);
    route.post("/demo/logout", demo::logout);
    route.get("/demo/me", demo::me).middleware(Authenticate);

    route.fallback(async || laravel::abort(404));
}
