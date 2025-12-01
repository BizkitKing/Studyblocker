// ✅ studyblocker test harness for database functions
// --------------------------------------------------
// This file defines integration-style tests for your DB helper functions.
// It uses an *in-memory* SQLite database so nothing is written to disk.

use rusqlite::{Connection, params};
use studyblocker::db::*; // assumes your db.rs module is exposed in lib.rs

fn setup_in_memory_db() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch(r#"
        CREATE TABLE rules (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            target TEXT NOT NULL,
            enabled INTEGER NOT NULL DEFAULT 1
        );
        CREATE TABLE schedules (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            rule_id INTEGER NOT NULL,
            start_time TEXT NOT NULL,
            end_time TEXT NOT NULL
        );
        CREATE TABLE activity (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            target TEXT NOT NULL,
            duration_seconds INTEGER NOT NULL,
            date TEXT DEFAULT CURRENT_TIMESTAMP
        );
    "#).unwrap();
    conn
}

#[test]
fn test_rule_enable_disable() {
    let conn = setup_in_memory_db();

    conn.execute("INSERT INTO rules (target, enabled) VALUES (?1, 1)", params!["example.com"]).unwrap();
    let id: i64 = conn.last_insert_rowid();

    enable_rule(&conn, id, false).unwrap();
    let enabled: bool = conn.query_row("SELECT enabled FROM rules WHERE id = ?1", params![id], |row| row.get(0)).unwrap();
    assert!(!enabled);
}

#[test]
fn test_add_and_get_schedule() {
    let conn = setup_in_memory_db();

    let rule_id = 1;
    conn.execute("INSERT INTO rules (target, enabled) VALUES ('test', 1)", []).unwrap();

    let sched_id = add_schedule(&conn, rule_id, "08:00", "12:00").unwrap();
    let schedules = get_schedules_for_rule(&conn, rule_id).unwrap();

    assert_eq!(schedules.len(), 1);
    assert_eq!(schedules[0].id, sched_id);
}

#[test]
fn test_log_and_get_activity() {
    let conn = setup_in_memory_db();

    log_activity(&conn, "discord", 3600).unwrap();
    log_activity(&conn, "youtube", 1800).unwrap();

    let activities = get_recent_activity(&conn, 10).unwrap();

    assert_eq!(activities.len(), 2);
    assert!(activities.iter().any(|a| a.target == "discord"));
    assert!(activities.iter().any(|a| a.target == "youtube"));
}

#[test]
fn test_remove_rule() {
    let conn = setup_in_memory_db();

    conn.execute("INSERT INTO rules (target, enabled) VALUES ('facebook.com', 1)", []).unwrap();
    let id = conn.last_insert_rowid();

    remove_rule(&conn, id).unwrap();
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM rules", [], |row| row.get(0)).unwrap();

    assert_eq!(count, 0);
}

// --------------------------------------------------
// 🧩 Future IPC Integration
// Once IPC is implemented, you’ll want a similar test harness that spawns
// the daemon and issues socket-based commands that trigger these DB functions.
// For example: `add_rule` → writes DB row → verify via query.
// --------------------------------------------------
