use laravel::cache;
use laravel::prelude::*;
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct DemoInput {
    #[validate(required, max_length(80))]
    name: String,
    #[validate(required, email, max_length(255))]
    email: String,
}

pub async fn validate(Valid(input): Valid<DemoInput>) -> Json<Value> {
    Json(json!({ "valid": true, "name": input.name, "email": input.email }))
}

pub async fn database() -> laravel::Result<Json<Value>> {
    let _count = User::query().count().await?;
    Ok(Json(json!({ "connected": true, "query": "users count" })))
}

pub async fn cached() -> laravel::Result<Json<Value>> {
    let token: String = cache::remember("rustlab:demo:token", 1.minutes(), async || {
        Ok(SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .to_string())
    })
    .await?;
    Ok(Json(json!({ "token": token, "ttl_seconds": 60 })))
}
