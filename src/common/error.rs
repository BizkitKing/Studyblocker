//! Centralized error handling for the daemon.

use thiserror::Error;

pub type DaemonResult<T> = Result<T, DaemonError>;

#[derive(Debug, Error)]
pub enum DaemonError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("i3 establish error: {0}")]
    I3Conn(#[from] i3ipc::EstablishError),

    #[error("i3 message error: {0}")]
    I3Msg(#[from] i3ipc::MessageError),

    #[error("Other error: {0}")]
    Other(String),
}

