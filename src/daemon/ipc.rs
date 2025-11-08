use serde::{Serialize, Deserialize};
use tokio::net::{UnixListener, UnixStream};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use std::path::Path;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::fs::remove_file;
use std::os::unix::fs::PermissionsExt;

use crate::common::error::DaemonResult;
use crate::daemon::{db, hosts}; // include hosts module

#[derive(Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum IpcCommand {
    AddRule { target: String },
    RemoveRule { id: i64 },
    ListRules,
    EnableRule { id: i64, enabled: bool },
    SetSchedule { start: String, end: String },
    GetSchedule,
}

#[derive(Debug, Serialize)]
pub struct IpcResponse {
    pub ok: bool,
    pub msg: Option<String>,
    pub data: Option<serde_json::Value>,
}

pub async fn start_ipc_server(socket_path: &str, conn: Arc<Mutex<rusqlite::Connection>>) -> DaemonResult<()> {
    if Path::new(socket_path).exists() {
        remove_file(socket_path)?;
    }

    let listener = UnixListener::bind(socket_path)?;
    println!("IPC server listening on {}", socket_path);
    
// Make the socket world-readable/writable (like chmod 666)
    if let Ok(metadata) = std::fs::metadata(socket_path) {
        let mut perms = metadata.permissions();
        perms.set_mode(0o666);
        std::fs::set_permissions(socket_path, perms)?;
    }


    loop {
        let (mut stream, _) = listener.accept().await?;
        let conn = conn.clone();
        tokio::spawn(async move {
            if let Err(e) = handle_client(&mut stream, conn).await {
                eprintln!("IPC client error: {e}");
            }
        });
    }
}

async fn handle_client(stream: &mut UnixStream, conn: Arc<Mutex<rusqlite::Connection>>) -> DaemonResult<()> {
    let mut buf = vec![0; 1024];
    let n = stream.read(&mut buf).await?;
    let text = String::from_utf8_lossy(&buf[..n]);

    let parsed: Result<IpcCommand, _> = serde_json::from_str(&text);
    let mut db_conn = conn.lock().await;

    let response = match parsed {
        Ok(cmd) => match cmd {
            IpcCommand::AddRule { target } => {
                println!("Received AddRule for target: {}", target);

                let id = db::add_rule(&db_conn, &target, "website")?;
                println!("Inserted into DB with id {}", id);
                // Block immediately in /etc/hosts
                if let Err(e) = hosts::block_sites(&[target.clone()]) {
                    eprintln!("Failed to block site in hosts: {}", e);
                }

                IpcResponse { ok: true, msg: None, data: Some(serde_json::json!(id)) }
            }

            IpcCommand::RemoveRule { id } => {
                // Get the rule’s target before removing
                if let Some(rule) = db::get_rule(&db_conn, id)? {
                    if let Err(e) = hosts::unblock_sites(&[rule.target.clone()]) {
                        eprintln!("Failed to unblock site: {}", e);
                    }
                }

                db::remove_rule(&db_conn, id)?;
                IpcResponse { ok: true, msg: None, data: None }
            }

            IpcCommand::ListRules => {
                let rules = db::list_rules(&db_conn)?;
                IpcResponse { ok: true, msg: None, data: Some(serde_json::json!(rules)) }
            }

            IpcCommand::EnableRule { id, enabled } => {
                db::enable_rule(&db_conn, id, enabled)?;

                // Fetch rule target
                if let Some(rule) = db::get_rule(&db_conn, id)? {
                    let site = rule.target;
                    if enabled {
                        if let Err(e) = hosts::block_sites(&[site.clone()]) {
                            eprintln!("Failed to block site: {}", e);
                        }
                    } else {
                        if let Err(e) = hosts::unblock_sites(&[site.clone()]) {
                            eprintln!("Failed to unblock site: {}", e);
                        }
                    }
                }

                IpcResponse { ok: true, msg: None, data: None }
            }

            IpcCommand::SetSchedule { start, end } => {
                db::set_schedule(&db_conn, &start, &end)?;
                IpcResponse { ok: true, msg: Some(format!("Schedule set from {} to {}", start, end)), data: None }
            }

            IpcCommand::GetSchedule => {
                let sched = db::get_schedule(&db_conn)?;
                IpcResponse {
                    ok: true,
                    msg: None,
                    data: Some(serde_json::json!(sched)),
                }
            }

        },

        Err(e) => IpcResponse {
            ok: false,
            msg: Some(format!("Invalid JSON: {}", e)),
            data: None,
        },
    };

    let resp_json = serde_json::to_string(&response)?;
    stream.write_all(resp_json.as_bytes()).await?;
    Ok(())
}

