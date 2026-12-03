use laravel::testing::prelude::*;

#[laravel::test]
async fn scheduler_records_its_heartbeat(app: Application) -> laravel::Result<()> {
    app::scheduled::heartbeat().await?;
    let last_run: Option<u64> = laravel::cache::get("rustlab:scheduler:heartbeat").await?;
    assert!(last_run.is_some());
    app.get("/api/lab/scheduler").await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn upload_requires_a_file(app: Application) {
    app.post("/api/lab/upload").json(json!({})).await.assert_unprocessable();
}

#[laravel::test]
async fn mail_uses_the_demo_transport(app: Application) {
    let _mail = laravel::mail::fake();
    app.post("/api/lab/mail").json(json!({})).await.assert_ok();
}

#[laravel::test]
async fn a_ping_is_broadcast(app: Application) {
    let broadcasts = laravel::broadcast::fake();
    app.post("/api/lab/broadcast").json(json!({})).await.assert_ok();
    broadcasts.assert_broadcasted_where::<app::events::LabPing>(|event| event.channels == ["rustlab"]);
}
