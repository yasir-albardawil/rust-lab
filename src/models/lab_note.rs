use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LabNote {
    pub id: u64,
    pub title: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
