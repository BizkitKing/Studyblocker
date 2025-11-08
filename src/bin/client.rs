// src/bin/client.rs
use std::env;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use serde_json::json;
use studyblocker::daemon::ipc::{IpcCommand, IpcResponse};

fn usage() {
    eprintln!("Usage: client <command> [args]");
    eprintln!("Commands:");
    eprintln!("  add <target>");
    eprintln!("  remove <id>");
    eprintln!("  list");
    eprintln!("  enable <id> <true|false>");
    eprintln!("  set-schedule <HH:MM> <HH:MM>");
    eprintln!("  get-schedule");
    eprintln!("  screentime  # show per-window focus breakdown");
}

fn send_json_to_socket(socket_path: &str, payload: String) -> Result<String, Box<dyn std::error::Error>> {
    let mut stream = UnixStream::connect(socket_path)?;
    stream.write_all(payload.as_bytes())?;
    let mut buf = String::new();
    stream.read_to_string(&mut buf)?;
    Ok(buf)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let socket_path = "/tmp/studyblocker.sock";

    if args.len() < 2 {
        usage();
        return Ok(());
    }

    let cmd = args[1].as_str();

    // Screentime command is async
    if cmd.eq_ignore_ascii_case("screentime") {
        let resp: IpcResponse = send_ipc_command(IpcCommand::ScreentimeBreakdown).await?;
        if let Some(data) = resp.data {
            println!("Screentime today:");
            for entry in data.as_array().unwrap_or(&vec![]) {
                println!(
                    "{} -> {} focus events",
                    entry["window_name"].as_str().unwrap_or("<unknown>"),
                    entry["focus_count"].as_i64().unwrap_or(0)
                );
            }
        }
        return Ok(());
    }

    // For other commands, use legacy JSON sender
    let payload = match cmd {
        "add" if args.len() == 3 => json!({ "cmd": "add_rule", "target": args[2] }).to_string(),
        "remove" if args.len() == 3 => {
            let id: i64 = args[2].parse().map_err(|_| "invalid id")?;
            json!({ "cmd": "remove_rule", "id": id }).to_string()
        }
        "list" if args.len() == 2 => json!({ "cmd": "list_rules" }).to_string(),
        "enable" if args.len() == 4 => {
            let id: i64 = args[2].parse().map_err(|_| "invalid id")?;
            let enabled: bool = args[3].parse().map_err(|_| "invalid bool")?;
            json!({ "cmd": "enable_rule", "id": id, "enabled": enabled }).to_string()
        }
        "set-schedule" if args.len() == 4 => {
            let start = args[2].clone();
            let end = args[3].clone();
            json!({ "cmd": "set_schedule", "start": start, "end": end }).to_string()
        }
        "get-schedule" if args.len() == 2 => json!({ "cmd": "get_schedule" }).to_string(),
        "send" if args.len() == 2 => {
            let mut stdin = String::new();
            std::io::stdin().read_to_string(&mut stdin)?;
            if stdin.trim().is_empty() {
                return Err("No JSON provided on stdin".into());
            }
            stdin
        }
        _ => {
            usage();
            return Ok(());
        }
    };

    println!("Connecting to socket at: {}", socket_path);
    match send_json_to_socket(socket_path, payload) {
        Ok(resp) => println!("Response: {}", resp),
        Err(e) => eprintln!("Error: {}", e),
    }

    Ok(())
}

// --- async IPC sender ---
async fn send_ipc_command(cmd: IpcCommand) -> Result<IpcResponse, Box<dyn std::error::Error>> {
    use tokio::net::UnixStream;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let socket_path = "/tmp/studyblocker.sock";
    let mut stream = UnixStream::connect(socket_path).await?;

    // Serialize IpcCommand
    let cmd_json = serde_json::to_string(&cmd)?;
    stream.write_all(cmd_json.as_bytes()).await?;

    let mut buf = vec![0u8; 1024];
    let n = stream.read(&mut buf).await?;
    let resp: IpcResponse = serde_json::from_slice(&buf[..n])?;
    Ok(resp)
}

