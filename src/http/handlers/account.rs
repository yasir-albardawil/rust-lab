use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::create;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::ValidRequest;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(80))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, unique(User::email))]
    email: String,
    #[validate(required, password, confirmed)]
    password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Account", props! { mode => "login" })
}

pub async fn show_register() -> Page {
    inertia::render("Account", props! { mode => "register" })
}

pub async fn register(auth: Auth<User>, form: ValidRequest<Register>) -> laravel::Result<Redirect> {
    let key = format!("rustlab-register:{}", form.request().ip());
    let limit = Limit::per_minute(3);
    rate_limit::check(&key, limit).await??;
    rate_limit::hit(&key, limit).await?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;
    auth.login(&user).await?;
    Ok(Redirect::to("/account"))
}

pub async fn login(auth: Auth<User>, form: ValidRequest<Login>) -> laravel::Result<Redirect> {
    let key = format!("rustlab-login:{}|{}", form.email, form.request().ip());
    let limit = Limit::per_minute(5);
    rate_limit::check(&key, limit).await??;
    if let Err(error) = auth.attempt(&form.email, &form.password).await {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }
    rate_limit::clear(&key).await?;
    Ok(Redirect::to("/account"))
}

pub async fn show(user: Authenticated<User>) -> Page {
    inertia::render("Account", props! { mode => "profile", name => &user.name })
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}
