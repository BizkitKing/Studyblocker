//! SQLite database management for rules, schedules, and activity logging.

use crate::common::error::DaemonResult;
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde::Serialize;
use rusqlite::OptionalExtension;
use std::collections::HashMap;

pub fn init_db(conn: &Connection) -> DaemonResult<&Connection> {
    conn.execute_batch(
        r#"
        CREATE TABLE IF NOT EXISTS rules (
            id INTEGER PRIMARY KEY,
            target TEXT NOT NULL,
            kind TEXT NOT NULL,
            enabled BOOLEAN NOT NULL DEFAULT 1
        );
        CREATE TABLE IF NOT EXISTS schedule (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            start_time TEXT NOT NULL,
            end_time TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS activity (
            id INTEGER PRIMARY KEY,
            target TEXT,
            duration_seconds INTEGER,
            date TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
        );
        CREATE TABLE IF NOT EXISTS screentime (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            window_name TEXT NOT NULL,
            timestamp INTEGER NOT NULL
        );
        "#,
    )?;
    Ok(conn)
}


/// Rule Management

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub id: i64,
    pub target: String,
    pub kind: String,
    pub enabled: bool,
}

pub fn add_rule(conn: &Connection, target: &str, kind: &str) -> DaemonResult<i64> {
    conn.execute(
        "INSERT INTO rules (target, kind, enabled) VALUES (?1, ?2, 1)",
        params![target, kind],
    )?;
    Ok(conn.last_insert_rowid())
}
pub fn list_rules(conn: &Connection) -> DaemonResult<Vec<Rule>> {
    let mut stmt = conn.prepare("SELECT id, target, kind, enabled FROM rules")?;
    let rows = stmt.query_map([], |row| {
        Ok(Rule {
            id: row.get(0)?,
            target: row.get(1)?,
            kind: row.get(2)?,
            enabled: row.get(3)?,
        })
    })?;

    Ok(rows.filter_map(|r| r.ok()).collect())
}

pub fn remove_rule(conn: &Connection, id: i64) -> DaemonResult<()> {
    conn.execute(
        "DELETE FROM rules WHERE id = ?1",
        params![id],
    )?;
    Ok(())
}

pub fn enable_rule(conn: &Connection, id: i64, enabled: bool) -> DaemonResult<()> {
    conn.execute(
        "UPDATE rules SET enabled = ?1 WHERE id = ?2",
        params![enabled, id],
    )?;
    Ok(())
}


pub fn get_rule(conn: &Connection, id: i64) -> DaemonResult<Option<Rule>> {
    let mut stmt = conn.prepare("SELECT id, target, kind, enabled FROM rules WHERE id = ?1")?;
    let rule = stmt
        .query_row([id], |row| {
            Ok(Rule {
                id: row.get(0)?,
                target: row.get(1)?,
                kind: row.get(2)?,
                enabled: row.get(3)?,
            })
        })
        .optional()?;
    Ok(rule)
}



/// Schedule Management
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Schedule {
    pub id: i64,
    pub rule_id: i64,
    pub start_time: String,
    pub end_time: String,
}

pub fn add_schedule(conn: &Connection, rule_id: i64, start: &str, end: &str) -> DaemonResult<i64> {
    conn.execute(
        "INSERT INTO schedules (rule_id, start_time, end_time) VALUES (?1, ?2, ?3)",
        params![rule_id, start, end],
    )?;
    Ok(conn.last_insert_rowid())
}
pub fn get_schedules_for_rule(conn: &Connection, rule_id: i64) -> DaemonResult<Vec<Schedule>> {
    let mut stmt = conn.prepare("SELECT id, rule_id, start_time, end_time FROM schedules WHERE rule_id = ?1")?;
    let rows = stmt.query_map(params![rule_id], |row| {
        Ok(Schedule {
            id: row.get(0)?,
            rule_id: row.get(1)?,
            start_time: row.get(2)?,
            end_time: row.get(3)?,
        })
    })?;

    Ok(rows.filter_map(|r| r.ok()).collect())
}


pub fn set_schedule(conn: &rusqlite::Connection, start: &str, end: &str) -> DaemonResult<()> {
    conn.execute("DELETE FROM schedule", [])?;
    conn.execute(
        "INSERT INTO schedule (start_time, end_time) VALUES (?1, ?2)",
        rusqlite::params![start, end],
    )?;
    Ok(())
}

pub fn get_schedule(conn: &rusqlite::Connection) -> DaemonResult<Option<(String, String)>> {
    let mut stmt = conn.prepare("SELECT start_time, end_time FROM schedule LIMIT 1")?;
    let mut rows = stmt.query([])?;
    if let Some(row) = rows.next()? {
        Ok(Some((row.get(0)?, row.get(1)?)))
    } else {
        Ok(None)
    }
}

/// Activity Tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Activity {
    pub id: i64,
    pub target: String,
    pub duration_seconds: i64,
    pub date: String,
}

pub fn log_activity(conn: &Connection, target: &str, duration_secs: i64) -> DaemonResult<()> {
    conn.execute(
        "INSERT INTO activity (target, duration_seconds, date) VALUES (?1, ?2, CURRENT_TIMESTAMP)",
        params![target, duration_secs],
    )?;
    Ok(())
}

pub fn get_recent_activity(conn: &Connection, limit: usize) -> DaemonResult<Vec<Activity>> {
    let mut stmt = conn.prepare(
        "SELECT id, target, duration_seconds, date FROM activity ORDER BY date DESC LIMIT ?1"
        )?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok(Activity {
            id: row.get(0)?,
            target: row.get(1)?,
            duration_seconds: row.get(2)?,
            date: row.get(3)?,
        })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}


#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    
    pub fn init_memory_db() -> DaemonResult<rusqlite::Connection> {
        let conn = Connection::open_in_memory()?;
        // run schema creation...
    Ok(conn)
    }

    #[test]
    fn test_add_and_get_schedule() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("
            CREATE TABLE schedules (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                rule_id INTEGER,
                start_time TEXT,
                end_time TEXT
            );
        ").unwrap();

        let id = add_schedule(&conn, 1, "08:00", "12:00").unwrap();
        let schedules = get_schedules_for_rule(&conn, 1).unwrap();
        assert_eq!(schedules.len(), 1);
        assert_eq!(schedules[0].id, id);
    }
}

pub fn get_screentime_summary(conn: &rusqlite::Connection) -> rusqlite::Result<HashMap<String, i64>> {
    let mut stmt = conn.prepare(
        "SELECT window_name, SUM(duration_sec) as total_time
         FROM screentime
         GROUP BY window_name
         ORDER BY total_time DESC;"
    )?;

    let mut rows = stmt.query([])?;
    let mut summary = HashMap::new();

    while let Some(row) = rows.next()? {
        let name: String = row.get(0)?;
        let total: i64 = row.get(1)?;
        summary.insert(name, total);
    }

    Ok(summary)
}
