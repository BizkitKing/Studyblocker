// src/lib.rs
//! studyblocker library root
//!
//! Public modules:
//! - common: shared config/error types
//! - daemon: background service (ipc, db, scheduler, tracker, blocker)

pub mod common;
pub mod daemon;

// Optional, small re-exports for convenience (choose what you want to expose)
pub use common::error::DaemonResult;
pub use daemon::db;        // make `studyblocker::db` accessible
// pub use daemon::ipc;       // make `studyblocker::ipc` accessible

