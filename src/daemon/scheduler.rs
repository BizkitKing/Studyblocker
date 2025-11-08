use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::{Local, NaiveTime};
use crate::daemon::{db, blocker::hosts};
use crate::common::error::DaemonResult;

/// Runs continuously, enforcing block/unblock based on schedule + DB rules.
pub async fn start_scheduler(conn: Arc<Mutex<rusqlite::Connection>>) -> DaemonResult<()> {
    loop {
        {
            let db_conn = conn.lock().await;

            // Load current schedule if available
            let sched = db::get_schedule(&db_conn)?;
            let (start, end) = if let Some((start_str, end_str)) = sched {
                let s = NaiveTime::parse_from_str(&start_str, "%H:%M").unwrap();
                let e = NaiveTime::parse_from_str(&end_str, "%H:%M").unwrap();
                (s, e)
            } else {
                // Default: 09:00–17:00
                (
                    NaiveTime::from_hms_opt(9, 0, 0).unwrap(),
                    NaiveTime::from_hms_opt(17, 0, 0).unwrap(),
                )
            };

            let now = Local::now().time();

            if now >= start && now <= end {
                println!("[scheduler] Within block window ({start}–{end}) — enforcing rules");

                // ✅ Get all enabled rules
                let rules = db::list_rules(&db_conn)?;
                let enabled_targets: Vec<String> = rules
                    .into_iter()
                    .filter(|r| r.enabled)
                    .map(|r| r.target)
                    .collect();

                if !enabled_targets.is_empty() {
                    if let Err(e) = hosts::block_sites(&enabled_targets) {
                        eprintln!("[scheduler] Failed to block sites: {e}");
                    } else {
                        println!("[scheduler] Blocked {} sites", enabled_targets.len());
                    }
                }
            } else {
                println!("[scheduler] Outside block window ({start}–{end}) — restoring hosts");
                if let Err(e) = hosts::restore_backup() {
                    eprintln!("[scheduler] Failed to restore hosts: {e}");
                }
            }
        }

        // Check every minute
        tokio::time::sleep(std::time::Duration::from_secs(60)).await;
    }
}

