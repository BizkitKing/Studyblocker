use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::{Local, NaiveTime, Timelike};
use crate::daemon::{db, blocker::hosts};
use crate::common::error::DaemonResult;

pub async fn start_scheduler(conn: Arc<Mutex<rusqlite::Connection>>) -> DaemonResult<()> {
    loop {
        // 🔹 Grab the DB connection
        let db_conn = conn.lock().await;

        // 🔹 Try to load schedule from DB
        let sched = db::get_schedule(&db_conn)?;
        drop(db_conn); // release DB lock ASAP

        // 🔹 Pick schedule: use DB if available, otherwise default
        let schedule = if let Some((start_str, end_str)) = sched {
            let start = NaiveTime::parse_from_str(&start_str, "%H:%M").unwrap();
            let end = NaiveTime::parse_from_str(&end_str, "%H:%M").unwrap();
            (start, end)
        } else {
            (
                NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                NaiveTime::from_hms_opt(17, 0, 0).unwrap(),
            )
        };

        // 🔹 Check current time
        let now = Local::now().time();

        if now >= schedule.0 && now <= schedule.1 {
            println!("[scheduler] Within block window — enforcing hosts rules");
            // In the future: query rules, call hosts::block_sites(...)
        } else {
            println!("[scheduler] Outside block window — restoring hosts");
            // In the future: hosts::restore_backup()
        }

        // 🔹 Sleep for a while before checking again
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}

