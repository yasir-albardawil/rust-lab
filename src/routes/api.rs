use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::lab;

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/lab/database", lab::database);
    route.get("/lab/cache", lab::cached);
    route.post("/lab/validate", lab::validate);
    route.fallback(async || laravel::abort(404));
}
