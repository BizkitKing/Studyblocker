use i3ipc::{I3EventListener, Subscription};
use i3ipc::event::{Event, inner::WindowChange};
use chrono::{DateTime, Local};
use std::sync::Arc;
use tokio::sync::Mutex;
use i3ipc::reply::Node;
use crate::common::error::DaemonResult;


pub async fn start_screentime_tracker(conn: Arc<Mutex<rusqlite::Connection>>) -> DaemonResult<()> {
    // Create listener
    let mut listener = I3EventListener::connect()?;
    listener.subscribe(&[Subscription::Window])?;

    println!("✅ Screentime tracker started...");

    // Listen for events indefinitely
    for event in listener.listen() {
        match event {
            Ok(Event::WindowEvent(ev)) => {
                if ev.change == i3ipc::event::inner::WindowChange::Focus {
                    
                    let window_name: String = match &ev.container.name {
                        Some(name) => name.clone(),
                        None => "<unnamed>".to_string(),
                    };
                    let timestamp: DateTime<Local> = Local::now();
                    let mut db_conn = conn.lock().await;
                    db_conn.execute(
                        "INSERT INTO screentime (window_name, timestamp) VALUES (?1, ?2)",
                        (&window_name, timestamp.to_rfc3339()),
                    )?;
                    println!("🪟 Focused window: {}", window_name);
                }
            }
            Err(e) => eprintln!("⚠️ i3 event error: {}", e),
            _ => {}
        }
    }

    Ok(())
}
