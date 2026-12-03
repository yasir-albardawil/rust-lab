use laravel::cache;
use laravel::prelude::*;
use laravel::schedule::{self, Schedule};
use std::time::{SystemTime, UNIX_EPOCH};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(heartbeat).every_minute();
    schedule.command("workflow:recover").every_five_minutes();
}

pub async fn heartbeat() -> laravel::Result<()> {
    let time = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    cache::put("rustlab:scheduler:heartbeat", time, 10.minutes()).await?;
    Ok(())
}
