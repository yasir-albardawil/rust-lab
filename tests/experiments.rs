use laravel::testing::prelude::*;

#[laravel::test]
async fn crud_round_trip_leaves_no_records(app: Application) {
    app.post("/api/lab/crud")
        .json(json!({}))
        .await
        .assert_ok();
    app.assert_database_count("lab_notes", 0).await;
}

#[laravel::test]
async fn event_dispatch_succeeds(app: Application) {
    app.post("/api/lab/event").json(json!({})).await.assert_ok();
}

#[laravel::test]
async fn storage_round_trip_succeeds(app: Application) {
    let _disk = laravel::storage::fake("local").unwrap();
    app.post("/api/lab/file").json(json!({})).await.assert_ok();
}

#[laravel::test]
async fn report_job_runs(app: Application) {
    let _disk = laravel::storage::fake("local").unwrap();
    app.post("/api/lab/job").json(json!({})).await.assert_ok();
}

#[laravel::test]
async fn report_is_dispatched(app: Application) {
    let queue = laravel::queue::fake();
    app.post("/api/lab/queue").json(json!({})).await.assert_ok();
    queue.assert_pushed::<app::jobs::GenerateReport>();
}

#[laravel::test]
async fn workflow_is_started(app: Application) {
    let workflows = laravel::workflow::fake();
    app.post("/api/lab/workflow").json(json!({})).await.assert_ok();
    workflows.assert_started::<app::workflows::ReportWorkflow>();
}
