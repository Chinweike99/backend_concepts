use crate::models::{SystemState, ToggleSwitchRequest, ToggleSwitchResponse};
use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};

use std::sync::Arc;
use tokio::sync::RwLock;

pub type SharedState = Arc<RwLock<SystemState>>;

pub async fn get_system_status(State(state): State<SharedState>) -> Json<SystemState> {
    let current_state = state.read().await;
    Json(current_state.clone())
}

pub async fn toggle_switch(State(state): State<SharedState>, Path(switch_name): Path<String>, Json(payload): Json<ToggleSwitchRequest>,) -> Result<Json<ToggleSwitchResponse>, (StatusCode, String)> {
    let mut current_state = state.write().await;
    if payload.turn_on && !current_state.grid_connected && current_state.battery_percentage < 15 {
        return Err((
                StatusCode::BAD_REQUEST,
                format!(
                    "Cannot turn on '{}': Battery critically low ({}%) while off-grid",
                    switch_name, current_state.battery_percentage
                ),

            ));
    }

    match current_state.switches.get_mut(&switch_name) {
        Some(switch_status) => {
            *switch_status = payload.turn_on;

            Ok(Json(ToggleSwitchResponse {
                switch_name: switch_name.clone(),
                is_on: payload.turn_on,
                message: format!(
                    "Switch '{}' turned {}",
                    switch_name,
                    if payload.turn_on { "ON" } else { "OFF" }
                ),
            }))
        }
        None => Err((
                StatusCode::NOT_FOUND,
                format!("Switch '{}' does not exist on this device", switch_name),
            )),
    }
}



