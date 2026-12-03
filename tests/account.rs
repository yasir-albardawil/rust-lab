use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_cannot_access_account(app: Application) {
    app.get("/account").await.assert_redirect();
}

#[laravel::test]
async fn account_page_is_available_to_authenticated_users(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/account").acting_as(&user).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn registration_persists_a_user(app: Application) {
    app.post("/register")
        .form([
            ("name", "Lab User"),
            ("email", "lab@example.com"),
            ("password", "RustLab-demo-123!"),
            ("password_confirmation", "RustLab-demo-123!"),
        ])
        .await
        .assert_redirect();
    app.assert_database_has("users", json!({ "email": "lab@example.com" })).await;
}
