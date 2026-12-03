use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use serde_json::{Value, json};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::events::ExampleEvent;
use crate::jobs::GenerateReport;
use crate::models::LabNote;
use crate::workflows::ReportWorkflow;

fn reference() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string()
}

pub async fn crud() -> laravel::Result<Json<Value>> {
    let mut note = create!(LabNote { title: "Created by RustLab" }).await?;
    let id = note.id;
    let original = LabNote::find_or_fail(id).await?.title;
    update!(note { title: "Updated by RustLab" }).await?;
    let updated = LabNote::find_or_fail(id).await?.title;
    let deleted = LabNote::query().filter(LabNote::id.eq(id)).delete().await?;
    Ok(Json(json!({
        "id": id, "created": original, "updated": updated, "deleted": deleted == 1
    })))
}

pub async fn file() -> laravel::Result<Json<Value>> {
    let path = format!("rustlab/files/{}.txt", reference());
    let content = "Hello from Laravel Rust";
    storage::put(&path, content).await?;
    let bytes = storage::get(&path).await?;
    storage::delete(&path).await?;
    Ok(Json(json!({ "bytes": bytes.len(), "verified": bytes.as_ref() == content.as_bytes() })))
}

pub async fn event() -> laravel::Result<Json<Value>> {
    ExampleEvent { id: 42 }.dispatch().await?;
    Ok(Json(json!({ "dispatched": true, "event": "ExampleEvent", "id": 42 })))
}

pub async fn job() -> laravel::Result<Json<Value>> {
    let reference = reference();
    GenerateReport { reference: reference.clone() }.dispatch_sync().await?;
    let path = format!("rustlab/jobs/{reference}.txt");
    let bytes = storage::get(&path).await?;
    storage::delete(&path).await?;
    Ok(Json(json!({ "completed": true, "bytes": bytes.len() })))
}

pub async fn queue() -> laravel::Result<Json<Value>> {
    let id = GenerateReport { reference: reference() }.dispatch().await?;
    Ok(Json(json!({ "dispatched": true, "job_id": id.to_string() })))
}

pub async fn workflow() -> laravel::Result<Json<Value>> {
    let id = ReportWorkflow { reference: reference() }.start().await?;
    Ok(Json(json!({ "started": true, "run_id": id.to_string() })))
}

#[laravel::input]
#[validate(anyone)]
pub struct UploadInput {
    #[validate(required, image, max_kilobytes(1024))]
    image: laravel::http::UploadedFile,
}

pub async fn upload(Valid(input): Valid<UploadInput>) -> laravel::Result<Json<Value>> {
    let path = input.image.store("rustlab/uploads").await?;
    let bytes = storage::get(&path).await?;
    storage::delete(&path).await?;
    Ok(Json(json!({ "uploaded": true, "bytes": bytes.len(), "retained": false })))
}

pub async fn scheduler() -> laravel::Result<Json<Value>> {
    let last_run: Option<u64> = laravel::cache::get("rustlab:scheduler:heartbeat").await?;
    Ok(Json(json!({ "last_run_unix": last_run, "interval_seconds": 60 })))
}

pub async fn mail() -> laravel::Result<Json<Value>> {
    use laravel::mail::{self, Message};
    mail::mailer("log")
        .to("demo@example.test")
        .send(Message::new().subject("RustLab test").text("Hello from Laravel Rust"))
        .await?;
    Ok(Json(json!({ "logged": true, "recipient": "demo@example.test" })))
}

pub async fn broadcast() -> laravel::Result<Json<Value>> {
    crate::events::LabPing { message: "Hello from RustLab".into() }.dispatch().await?;
    Ok(Json(json!({ "published": true, "channel": "rustlab" })))
}
