//! Entry point for the studyblock daemon.
//! Handles command-line arguments and launches the background service.

mod daemon;
mod common;

use daemon::run_daemon;
use common::error::DaemonResult;

#[tokio::main]
async fn main() -> DaemonResult<()> {
    println!("Starting studyblock daemon...");
    run_daemon().await
}

