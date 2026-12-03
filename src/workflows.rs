use laravel::queue::Queueable;
use laravel::workflow::{Run, workflow};

#[derive(Queueable)]
pub struct ReportWorkflow {
    pub reference: String,
}

#[workflow]
impl ReportWorkflow {
    async fn handle(self, run: &Run) -> laravel::Result<()> {
        run.step("prepare", async {
            tracing::info!(reference = %self.reference, "Preparing lab report");
            Ok(())
        })
        .await?;
        run.step("complete", async {
            tracing::info!(reference = %self.reference, "Lab report completed");
            Ok(())
        })
        .await?;
        Ok(())
    }
}
