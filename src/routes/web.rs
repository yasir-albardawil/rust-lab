use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{account, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/login", account::show_login);
    route.post("/login", account::login);
    route.get("/register", account::show_register);
    route.post("/register", account::register);
    route.get("/account", account::show);
    route.post("/logout", account::logout);

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
