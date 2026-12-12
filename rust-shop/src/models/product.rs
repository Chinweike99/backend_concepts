use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Serialize, FromRow)]
pub struct Product {
    pub id: Uuid,
    pub name: String,
    pub description: String,
    pub category: String,
    pub price_kobo: i64, // Always store money in lowest unit (kobo), never floats!
    pub stock: i32,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub name: String,
    pub description: String,
    pub category: String,
    pub price_kobo: i64,
    pub stock: i32,
}

// Query parameters for GET /api/products?category=solar&max_price=5000000
#[derive(Debug, Deserialize)]
pub struct ProductFilter {
    pub category: Option<String>,
    pub max_price: Option<i64>,
}

