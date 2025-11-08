use std::fs::{self, OpenOptions};
use std::io::{self, Write, BufRead, BufReader};
use std::path::Path;
use nix::unistd::geteuid;
use std::collections::HashSet;


/// hosts file path
const HOSTS_PATH: &str = "/etc/hosts";
/// store a backup before changing anything
const BACKUP_PATH: &str = "/etc/hosts.studyblocker.backup";


/// Add entries to /etc/hosts for blocking
pub fn block_sites(sites: &[String]) -> io::Result<()> {
    println!("Attempting to open {}", HOSTS_PATH);
    println!("Effective UID: {}", geteuid());
    
    // Always back up before editing
    if !Path::new(BACKUP_PATH).exists() {
        fs::copy(HOSTS_PATH, BACKUP_PATH)?;
    }
    // Read all current lines into a HashSet for fast lookup
    let existing_lines = fs::File::open(HOSTS_PATH)
        .map(BufReader::new)
        .and_then(|reader| {
            let mut set = HashSet::new();
            for line in reader.lines().flatten() {
                set.insert(line.trim().to_string());
            }
            Ok(set)
        })?;

    let mut file = match OpenOptions::new()
        .append(true)
        .create(false)
        .open(HOSTS_PATH)
    {
    Ok(f) => f,
    Err(e) => {
        eprintln!("Error opening hosts file: {:?}", e);
        return Err(e);
        }
    };

    for site in sites {
        let ipv4_line = format!("127.0.0.1 {}", site);
        let ipv6_line = format!("::1 {}", site);

        // Only write if neither version is already in hosts
        if !existing_lines.contains(&ipv4_line) && !existing_lines.contains(&ipv6_line) {
            writeln!(file, "{}", ipv4_line)?;
            writeln!(file, "{}", ipv6_line)?;
            println!("Added {} to hosts", site);
        } else {
            println!("{} already exists in hosts, skipping", site);
        }
    }

    Ok(())
}

/// Remove blocking entries (for unblocking)
pub fn unblock_sites(sites: &[String]) -> io::Result<()> {
    let original = fs::File::open(HOSTS_PATH)?;
    let reader = BufReader::new(original);
    let mut new_content = String::new();

    for line in reader.lines() {
        let line = line?;
        if !sites.iter().any(|s| line.contains(s)) {
            new_content.push_str(&line);
            new_content.push('\n');
        }
    }

    fs::write(HOSTS_PATH, new_content)?;
    Ok(())
}

/// Restore from backup (in case something goes wrong)
pub fn restore_backup() -> io::Result<()> {
    if Path::new(BACKUP_PATH).exists() {
        fs::copy(BACKUP_PATH, HOSTS_PATH)?;
    }
    Ok(())
}

