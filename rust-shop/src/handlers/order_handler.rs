use crate::{
    error::AppError,
    extractors::auth::AuthUser,
    models::order::{CheckoutResponse, CreateOrderRequest, Order},
    services::order_service,
    state::AppState,
};
use axum::{
    body::Bytes,
    extract::State,
    http::{HeaderMap, StatusCode},
    Json,
};

pub async fn checkout(
    user: AuthUser,
    State(state): State<AppState>,
    Json(payload): Json<CreateOrderRequest>,
) -> Result<(StatusCode, Json<CheckoutResponse>), AppError> {
    let res = order_service::create_order(&state, user.user_id, payload).await?;
    Ok((StatusCode::CREATED, Json(res)))
}

pub async fn get_my_orders(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Vec<Order>>, AppError> {
    let orders = order_service::get_my_orders(&state, user.user_id).await?;
    Ok(Json(orders))
}

pub async fn paystack_webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<StatusCode, AppError> {
    let signature = headers
        .get("x-paystack-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing x-paystack-signature header".into()))?;

    order_service::process_paystack_webhook(&state, signature, &body).await?;
    Ok(StatusCode::OK)
}

