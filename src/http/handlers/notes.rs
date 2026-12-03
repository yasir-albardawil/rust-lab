use laravel::auth::Authenticated;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;

use crate::models::{User, UserNote};

#[laravel::input]
#[validate(authenticated)]
pub struct NoteInput {
    #[validate(required, max_length(120))]
    title: String,
}

pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let notes = UserNote::query()
        .filter(UserNote::user_id.eq(user.id))
        .order_by(UserNote::id.desc())
        .paginate(10)
        .await?;
    Ok(inertia::render("Notes", props! { notes => notes, owner => &user.name }))
}

pub async fn store(user: Authenticated<User>, Valid(form): Valid<NoteInput>) -> laravel::Result<Redirect> {
    create!(UserNote { user_id: user.id, title: &form.title }).await?;
    Ok(Redirect::to("/notes"))
}

pub async fn edit(user: Authenticated<User>, Params(id): Params<u64>, Valid(form): Valid<NoteInput>) -> laravel::Result<Redirect> {
    let mut note = UserNote::query()
        .filter(UserNote::user_id.eq(user.id))
        .find_or_fail(id)
        .await?;
    update!(note { title: &form.title }).await?;
    Ok(Redirect::to("/notes"))
}

pub async fn destroy(user: Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let deleted = UserNote::query()
        .filter(UserNote::user_id.eq(user.id) & UserNote::id.eq(id))
        .delete()
        .await?;
    if deleted == 0 {
        return Err(laravel::abort(404));
    }
    Ok(Redirect::to("/notes"))
}
