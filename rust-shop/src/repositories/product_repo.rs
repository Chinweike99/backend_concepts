use crate::{
    error::AppError,
    models::product::{CreateProductRequest, Product, ProductFilter},
};
use sqlx::{PgPool, Postgres, QueryBuilder};
use uuid::Uuid;

pub async fn create_product(pool: &PgPool, req: CreateProductRequest) -> Result<Product, AppError> {
    let product = sqlx::query_as::<_, Product>(
        r#"
        INSERT INTO products (id, name, description, category, price_kobo, stock)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING id, name, description, category, price_kobo, stock, created_at
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(req.name)
    .bind(req.description)
    .bind(req.category)
    .bind(req.price_kobo)
    .bind(req.stock)
    .fetch_one(pool)
    .await?;

    Ok(product)
}

pub async fn list_products(pool: &PgPool, filter: ProductFilter) -> Result<Vec<Product>, AppError> {
    let mut qb: QueryBuilder<Postgres> = QueryBuilder::new(
        "SELECT id, name, description, category, price_kobo, stock, created_at FROM products WHERE 1=1",
    );

    if let Some(category) = filter.category {
        qb.push(" AND category = ");
        qb.push_bind(category);
    }

    if let Some(max_price) = filter.max_price {
        qb.push(" AND price_kobo <= ");
        qb.push_bind(max_price);
    }

    qb.push(" ORDER BY created_at DESC");

    let products = qb.build_query_as::<Product>().fetch_all(pool).await?;
    Ok(products)
}

