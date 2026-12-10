use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct SystemState {
    pub device_id: String,
    pub battery_percentage: u8,
    pub grid_connected: bool,
    // Maps switch names (e.g., "living_room_ac") -> true (ON) / false (OFF)
    pub switches: HashMap<String, bool>,
}

// Incoming JSON body from the mobile app: { "turn_on": true }
#[derive(Debug, Deserialize)]
pub struct ToggleSwitchRequest {
    pub turn_on: bool,
}

// Outgoing JSON response when a switch changes
#[derive(Debug, Serialize)]
pub struct ToggleSwitchResponse {
    pub switch_name: String,
    pub is_on: bool,
    pub message: String,
}




