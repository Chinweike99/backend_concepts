use crate::{
    error::AppError,
    extractors::auth::AuthUser,
    models::user::{AuthResponse, LoginRequest, SignupRequest, UserProfile},
    services::auth_service,
    state::AppState,
};
use axum::{extract::State, http::StatusCode, Json};

pub async fn signup(
    State(state): State<AppState>,
    Json(payload): Json<SignupRequest>,
) -> Result<(StatusCode, Json<AuthResponse>), AppError> {
    let res = auth_service::signup(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, AppError> {
    let res = auth_service::login(&state, payload).await?;
    Ok(Json(res))
}

pub async fn get_profile(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<UserProfile>, AppError> {
    let profile = auth_service::get_profile(&state, user.user_id).await?;
    Ok(Json(profile))
}

