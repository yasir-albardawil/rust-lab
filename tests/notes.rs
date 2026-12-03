use app::models::{User, UserNote};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_user_can_create_a_note(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.post("/notes")
        .acting_as(&user)
        .form([("title", "My first note")])
        .await
        .assert_redirect();
    app.assert_database_has("user_notes", json!({ "user_id": user.id, "title": "My first note" })).await;
    Ok(())
}

#[laravel::test]
async fn notes_cannot_be_changed_by_another_user(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let stranger = User::factory().create().await?;
    let note = create!(UserNote { user_id: owner.id, title: "Private note" }).await?;
    let url = format!("/notes/{}", note.id);
    app.put(&url).acting_as(&stranger).form([("title", "Changed")]).await.assert_not_found();
    app.delete(&url).acting_as(&stranger).await.assert_not_found();
    app.assert_database_has("user_notes", json!({ "id": note.id, "title": "Private note" })).await;
    Ok(())
}

#[laravel::test]
async fn notes_are_available_to_the_owner(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    app.get("/notes").acting_as(&user).await.assert_ok();
    Ok(())
}
