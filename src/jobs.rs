use laravel::queue::{Queueable, job};
use laravel::storage;

#[derive(Queueable)]
pub struct GenerateReport {
    pub reference: String,
}

#[job]
impl GenerateReport {
    async fn handle(self) -> laravel::Result<()> {
        storage::put(&format!("rustlab/jobs/{}.txt", self.reference), "RustLab report generated")
            .await?;
        Ok(())
    }
}
