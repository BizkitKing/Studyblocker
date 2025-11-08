//! Core daemon module — spawns IPC server, scheduler, and tracker.

pub mod ipc;
pub mod db;
pub mod tracker;
pub mod blocker;
pub mod scheduler;
use std::path::Path;
use crate::common::error::DaemonResult;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio;
use crate::daemon::blocker::hosts;
// use crate::daemon::scheduler;

/// Entry point for the background daemon logic.
pub async fn run_daemon() -> DaemonResult<()> {
    use std::sync::Arc;
    use tokio::sync::Mutex;

    // Open database
    let db_conn = rusqlite::Connection::open("/var/lib/studyblocker/studyblocker.db")?;
    db::init_db(&db_conn)?; // Make sure tables exist

    // Wrap it in Arc<Mutex> for async shared access
    let db_conn_arc = Arc::new(Mutex::new(db_conn));

    // Start the scheduler in the background
    tokio::spawn({
        let db_conn_arc = db_conn_arc.clone();
        async move {
            if let Err(e) = scheduler::start_scheduler(db_conn_arc).await {
                eprintln!("Scheduler failed: {e}");
            }
        }
    });


    // Start the IPC server (await it since it runs the main loop)
    let socket_path = "/tmp/studyblocker.sock";
    ipc::start_ipc_server(socket_path, db_conn_arc).await
}

