use crate::{
    error::AppError,
    extractors::auth::AuthUser,
    models::product::{CreateProductRequest, Product, ProductFilter},
    services::product_service,
    state::AppState,
};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};

pub async fn create_product(
    _user: AuthUser, // Requires valid JWT
    State(state): State<AppState>,
    Json(payload): Json<CreateProductRequest>,
) -> Result<(StatusCode, Json<Product>), AppError> {
    let product = product_service::create_product(&state, payload).await?;
    Ok((StatusCode::CREATED, Json(product)))
}

pub async fn list_products(
    State(state): State<AppState>,
    Query(filter): Query<ProductFilter>,
) -> Result<Json<Vec<Product>>, AppError> {
    let products = product_service::list_products(&state, filter).await?;
    Ok(Json(products))
}

