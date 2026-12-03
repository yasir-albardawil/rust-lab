use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("lab_notes", |table| {
            table.id();
            table.string("title");
            table.timestamps();
        })
        .await
}
