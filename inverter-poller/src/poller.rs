use crate::models::InverterTelemetry;
use reqwest::Client;
use std::error::Error;

pub async fn fetch_telemetry(
        client: &Client,
        url: &str,
    ) -> Result<InverterTelemetry, Box<dyn Error>> {
    let telemetry = client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<InverterTelemetry>()
        .await?;

     Ok(telemetry)
}


pub fn evaluate_health(data: &InverterTelemetry) {
    println!(
            "[{}] Battery: {}% | Grid: {} | Load: {:.1}W | Main Switch: {}",
            data.device_id,
            data.battery_percentage,
            if data.grid_connected { "ONLINE" } else { "OFFLINE" },
            data.load_watts,
            if data.switch_main_on { "ON" } else { "OFF" }
        );

    if !data.grid_connected && data.battery_percentage <= 20 {
        println!(
            "Critical ALERT: Low battery ({}%) while grid is offline! Consider shedding non-essential switches.",
            data.battery_percentage
        );
    }
}
