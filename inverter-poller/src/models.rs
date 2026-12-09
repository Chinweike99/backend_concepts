use serde::{Deserialize, Serialize};

// `#[derive(...)]` automatically generates code at compile time!
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InverterTelemetry {
    pub device_id: String,
    pub battery_percentage: u8,
    pub grid_connected: bool,
    pub load_watts: f32,
    pub switch_main_on: bool,
}
