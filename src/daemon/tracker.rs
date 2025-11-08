//! Tracks app usage time and logs to database.

use crate::common::error::DaemonResult;

pub async fn run_tracker() -> DaemonResult<()> {
    // TODO: Monitor /proc or use ps to detect running apps and log usage.
    Ok(())
}

