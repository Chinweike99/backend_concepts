use crate::{
    error::AppError,
    models::product::{CreateProductRequest, Product, ProductFilter},
    repositories::product_repo,
    state::AppState,
};

pub async fn create_product(state: &AppState, req: CreateProductRequest) -> Result<Product, AppError> {
    if req.price_kobo <= 0 {
        return Err(AppError::BadRequest("Price must be greater than 0 kobo".into()));
    }
    product_repo::create_product(&state.db, req).await
}

pub async fn list_products(state: &AppState, filter:ProductFilter) -> Result<Vec<Product>, AppError> {
    product_repo::list_products(&state.db, filter).await
}
