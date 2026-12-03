use laravel::prelude::*;
use serde_json::json;

use crate::http::handlers::{experiments, lab};

pub fn routes(route: &mut Router) {
    route.get("/version", async || Json(json!({ "laravel": laravel::VERSION })));
    route.get("/lab/database", lab::database);
    route.get("/lab/cache", lab::cached);
    route.post("/lab/validate", lab::validate);
    route.post("/lab/crud", experiments::crud);
    route.post("/lab/file", experiments::file);
    route.post("/lab/event", experiments::event);
    route.post("/lab/job", experiments::job);
    route.post("/lab/queue", experiments::queue);
    route.post("/lab/workflow", experiments::workflow);
    route.post("/lab/upload", experiments::upload);
    route.get("/lab/scheduler", experiments::scheduler);
    route.post("/lab/mail", experiments::mail);
    route.post("/lab/broadcast", experiments::broadcast);
    route.fallback(async || laravel::abort(404));
}
