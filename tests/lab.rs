use laravel::testing::prelude::*;

#[laravel::test]
async fn database_query_succeeds(app: Application) {
    app.get("/api/lab/database")
        .await
        .assert_ok()
        .assert_json(json!({ "connected": true, "query": "users count" }));
}

#[laravel::test]
async fn cache_returns_a_token(app: Application) {
    app.get("/api/lab/cache").await.assert_ok();
}

#[laravel::test]
async fn valid_input_is_accepted(app: Application) {
    app.post("/api/lab/validate")
        .json(json!({ "name": "Demo", "email": "demo@example.com" }))
        .await
        .assert_ok()
        .assert_json(json!({ "valid": true, "name": "Demo", "email": "demo@example.com" }));
}

#[laravel::test]
async fn invalid_input_is_rejected(app: Application) {
    app.post("/api/lab/validate")
        .json(json!({ "name": "", "email": "invalid" }))
        .await
        .assert_unprocessable();
}

#[laravel::test]
async fn unknown_route_is_not_found(app: Application) {
    app.get("/api/lab/missing").await.assert_not_found();
}
