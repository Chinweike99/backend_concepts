use crate::{error::AppError, models::order::Order};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

pub async fn insert_order(
    conn: &mut PgConnection,
    order_id: Uuid,
    user_id: Uuid,
    reference: &str,
    total_amount_kobo: i64,
    access_code: &str,
) -> Result<Order, AppError> {
    let order = sqlx::query_as::<_, Order>(
        r#"
        INSERT INTO orders (id, user_id, reference, total_amount_kobo, status, paystack_access_code)
        VALUES ($1, $2, $3, $4, 'pending', $5)
        RETURNING id, user_id, reference, total_amount_kobo, status, paystack_access_code, created_at
        "#,
    )
    .bind(order_id)
    .bind(user_id)
    .bind(reference)
    .bind(total_amount_kobo)
    .bind(access_code)
    .fetch_one(conn)
    .await?;

    Ok(order)
}

pub async fn insert_order_item(
    conn: &mut PgConnection,
    order_id: Uuid,
    product_id: Uuid,
    quantity: i32,
    unit_price_kobo: i64,
) -> Result<(), AppError> {
    sqlx::query(
        r#"
        INSERT INTO order_items (id, order_id, product_id, quantity, unit_price_kobo)
        VALUES ($1, $2, $3, $4, $5)
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(order_id)
    .bind(product_id)
    .bind(quantity)
    .bind(unit_price_kobo)
    .execute(conn)
    .await?;

    Ok(())
}

pub async fn mark_order_paid(pool: &PgPool, reference: &str) -> Result<u64, AppError> {
    // Idempotent update: only transitions 'pending' -> 'paid'
    let res = sqlx::query(
        "UPDATE orders SET status = 'paid' WHERE reference = $1 AND status = 'pending'",
    )
    .bind(reference)
    .execute(pool)
    .await?;

    Ok(res.rows_affected())
}

pub async fn list_user_orders(pool: &PgPool, user_id: Uuid) -> Result<Vec<Order>, AppError> {
    let orders = sqlx::query_as::<_, Order>(
        r#"
        SELECT id, user_id, reference, total_amount_kobo, status, paystack_access_code, created_at
        FROM orders
        WHERE user_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(orders)
}

