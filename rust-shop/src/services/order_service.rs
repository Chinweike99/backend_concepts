use crate::{
    error::AppError,
    models::{
        order::{CheckoutResponse, CreateOrderRequest, Order},
        product::Product,
    },
    repositories::{order_repo, user_repo},
    services::paystack_service,
    state::AppState,
};
use serde_json::Value;
use uuid::Uuid;

pub async fn create_order(
    state: &AppState,
    user_id: Uuid,
    req: CreateOrderRequest,
) -> Result<CheckoutResponse, AppError> {
    if req.items.is_empty() {
        return Err(AppError::BadRequest("Order must contain at least one item".into()));
    }

    let user = user_repo::find_by_id(&state.db, user_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".into()))?;

    // 1. Start an ACID PostgreSQL transaction
    let mut tx = state.db.begin().await?;

    let mut total_amount_kobo: i64 = 0;
    let mut validated_items: Vec<(Uuid, i32, i64)> = Vec::new();

    for item in &req.items {
        if item.quantity <= 0 {
            return Err(AppError::BadRequest("Quantity must be greater than 0".into()));
        }

        // `FOR UPDATE` locks this product row until `tx.commit()` finishes!
        // Prevents race conditions if two users buy the last item simultaneously.
        let product = sqlx::query_as::<_, Product>(
            "SELECT id, name, description, category, price_kobo, stock, created_at FROM products WHERE id = $1 FOR UPDATE",
        )
        .bind(item.product_id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Product {} not found", item.product_id)))?;

        if product.stock < item.quantity {
            return Err(AppError::BadRequest(format!(
                "Insufficient stock for '{}'. Available: {}",
                product.name, product.stock
            )));
        }

        // Deduct stock inside the transaction
        sqlx::query("UPDATE products SET stock = stock - $1 WHERE id = $2")
            .bind(item.quantity)
            .bind(product.id)
            .execute(&mut *tx)
            .await?;

        total_amount_kobo += product.price_kobo * (item.quantity as i64);
        validated_items.push((product.id, item.quantity, product.price_kobo));
    }

    // 2. Generate unique Paystack reference and initialize transaction
    let order_id = Uuid::new_v4();
    let reference = format!("LYDSHOP-{}", Uuid::new_v4().simple());

    let paystack_data =
        paystack_service::initialize_transaction(state, &user.email, total_amount_kobo, &reference)
            .await?;

    // 3. Save Order and Order Items inside the transaction
    let order = order_repo::insert_order(
        &mut tx,
        order_id,
        user.id,
        &reference,
        total_amount_kobo,
        &paystack_data.access_code,
    )
    .await?;

    for (prod_id, qty, unit_price) in validated_items {
        order_repo::insert_order_item(&mut tx, order.id, prod_id, qty, unit_price).await?;
    }

    // 4. Commit transaction! If anything returned `Err(?)` above, Postgres auto-rolls back.
    tx.commit().await?;

    Ok(CheckoutResponse {
        order,
        payment_url: paystack_data.authorization_url,
    })
}

pub async fn process_paystack_webhook(
    state: &AppState,
    signature: &str,
    raw_body: &[u8],
) -> Result<(), AppError> {
    if !paystack_service::verify_webhook_signature(&state.paystack_secret, raw_body, signature) {
        return Err(AppError::Unauthorized("Invalid Paystack webhook signature".into()));
    }

    let event: Value = serde_json::from_slice(raw_body)
        .map_err(|_| AppError::BadRequest("Invalid JSON payload".into()))?;

    if event["event"].as_str() == Some("charge.success") {
        if let Some(reference) = event["data"]["reference"].as_str() {
            let updated = order_repo::mark_order_paid(&state.db, reference).await?;
            println!("✅ Paystack webhook processed for ref={reference} (rows updated: {updated})");
        }
    }

    Ok(())
}

pub async fn get_my_orders(state: &AppState, user_id: Uuid) -> Result<Vec<Order>, AppError> {
    order_repo::list_user_orders(&state.db, user_id).await
}

