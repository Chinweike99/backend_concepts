mod models;
mod poller;

use models::InverterTelemetry;
use reqwest::Client;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time;

#[tokio::main]
async fn main() {
    let server_addr = "127.0.0.1:8085";
    let endpoint_url = format!("http://{}/telemetry", server_addr);

    tokio::spawn(async move {
        run_mock_inverter(server_addr).await;
    });
    // Give the mock server 100ms to bind to the port
    time::sleep(Duration::from_millis(100)).await;

    let client = Client::builder()
        .timeout(Duration::from_secs(3))
        .build()
        .expect("Failed to build HTTP client");

    // Create a ticker that fires every 3 secs
    let mut interval = time::interval(Duration::from_secs(3));
    println!("Starting LYD Inverter Poller (Press Ctrl+C to stop)...\n");
    
    loop {
        interval.tick().await;


        match poller::fetch_telemetry(&client, &endpoint_url).await {
            Ok(data) => poller::evaluate_health(&data),
            Err(err) => eprintln!("Polling error (will retry): {err}"),
        }
    }
}

async fn run_mock_inverter(addr: &str) {
    let listener = TcpListener::bind(addr).await.expect("Failed to bind port");
    let mut simulated_battery: u8 = 26;

    loop {
        if let Ok((mut socket, _)) = listener.accept().await {
            if simulated_battery > 10 {
                simulated_battery -= 2;
            }

            let payload = InverterTelemetry {
                device_id: "LYD-INV-001".to_string(),
                battery_percentage: simulated_battery,
                grid_connected: false,
                load_watts: 1450.5,
                switch_main_on: true,
            };

            let json_body = serde_json::to_string(&payload).unwrap();
            let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    json_body.len(),
                    json_body
                );

            let mut buf = [0u8; 512];
            let _ = socket.read(&mut buf).await;
            let _ = socket.write_all(response.as_bytes()).await;
        }

    }
}



