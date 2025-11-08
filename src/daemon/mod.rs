//! Core daemon module — spawns IPC server, scheduler, and tracker.

pub mod ipc;
pub mod db;
pub mod tracker;
pub mod blocker;
pub mod scheduler;
use crate::common::error::DaemonResult;
use std::sync::Arc;
use tokio::sync::Mutex;
use tokio;
use crate::daemon::blocker::hosts;
use std::future;
// use crate::daemon::scheduler;

/// Entry point for the background daemon logic.
pub async fn run_daemon() -> DaemonResult<()> {
    let db_conn = rusqlite::Connection::open("/var/lib/studyblocker/studyblocker.db")?;
    db::init_db(&db_conn)?;
    let db_conn = Arc::new(Mutex::new(db_conn));

    let socket_path = "/tmp/studyblocker.sock";

    // Spawn IPC server and tracker
    let ipc_conn = db_conn.clone();
    tokio::spawn(async move {
        let _ = crate::daemon::ipc::start_ipc_server(socket_path, ipc_conn).await;
    });

    let tracker_conn = db_conn.clone();
    tokio::spawn(async move {
        let _ = crate::daemon::tracker::screentime::start_screentime_tracker(tracker_conn).await;
    });

    println!("🚀 Daemon fully started!");
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
    }
}

