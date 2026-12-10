mod handlers;
mod models;

use axum::{
    routing::{get, post},
    Router,
};
use handlers::{get_system_status, toggle_switch, SharedState};
use models::SystemState;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tokio::time;

#[tokio::main]
async fn main() {
    let mut initial_switches = HashMap::new();
    initial_switches.insert("main_lighting".to_string(), true);
    initial_switches.insert("kitchen_ac".to_string(), false);
    initial_switches.insert("water_heater".to_string(), false);
    
    let shared_state: SharedState = Arc::new(RwLock::new(SystemState {
        device_id: "LYD-HOME-01".to_string(),
        battery_percentage: 85,
        grid_connected: false,
        switches: initial_switches,
    }));

    let bg_state = Arc::clone(&shared_state);
    tokio::spawn(async move {
        let mut interval = time::interval(Duration::from_secs(10));
        loop {
            interval.tick().await;
            let mut state = bg_state.write().await;
            if !state.grid_connected && state.battery_percentage > 10 {
                state.battery_percentage -= 1;
                println!(
                    "[Background Worker] Battery drained to {}%",
                    state.battery_percentage
                );
            }
        }
    });
    
    // Build the Axum Router and attach shared_state
    let app = Router::new()
        .route("/api/status", get(get_system_status))
        .route("/api/switches/{switch_name}", post(toggle_switch))
        .with_state(shared_state);

    let listener = TcpListener::bind("0.0.0.0:3000")
        .await
        .expect("Failed to bind port 3000");

    println!("🚀 LYD Smart-Switch API listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();

}
