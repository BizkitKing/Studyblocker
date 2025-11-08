use std::os::unix::net::UnixStream;
use std::io::{Read, Write};
use serde_json::json;
use std::env;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: client <command> [args]");
        eprintln!("Commands:");
        eprintln!("  add <target>");
        eprintln!("  remove <id>");
        eprintln!("  list");
        eprintln!("  enable <id> <true|false>");
        return Ok(());
    }

    let socket_path = "/tmp/studyblocker.sock";

    let cmd = match args[1].as_str() {
        "add" if args.len() == 3 => {
            json!({ "cmd": "add_rule", "target": args[2] })
        }
        "remove" if args.len() == 3 => {
            let id: i64 = args[2].parse().expect("Invalid id");
            json!({ "cmd": "remove_rule", "id": id })
        }
        "list" => {
            json!({ "cmd": "list_rules" })
        }
        "enable" if args.len() == 4 => {
            let id: i64 = args[2].parse().expect("Invalid id");
            let enabled: bool = args[3].parse().expect("Invalid bool (true/false)");
            json!({ "cmd": "enable_rule", "id": id, "enabled": enabled })
        }
        _ => {
            eprintln!("Invalid command or args. Run without arguments for help.");
            return Ok(());
        }
    };

    // Connect to the daemon socket
    println!("Connecting to socket at: {socket_path}");
    let mut stream = UnixStream::connect(socket_path)?;

    // Send JSON command
    let cmd_str = serde_json::to_string(&cmd)?;
    stream.write_all(cmd_str.as_bytes())?;

    // Read response
    let mut buf = String::new();
    stream.read_to_string(&mut buf)?;

    println!("Response: {buf}");
    Ok(())
}

