mod error;
mod extractors;
mod handlers;
mod models;
mod repositories;
mod services;
mod state;

use axum::{
    routing::{get, post},
    Router,
};
// use handlers::auth_handler::{get_profile, login, signup};
use handlers::{
    auth_handler::{get_profile, login, signup},
    order_handler::{checkout, get_my_orders, paystack_webhook},
    product_handler::{create_product, list_products},
};
use reqwest::Client;
use sqlx::postgres::PgPoolOptions;
use state::AppState;
use std::env;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let jwt_secret = env::var("JWT_SECRET").expect("JWT_SECRET must be set");
    let paystack_secret = env::var("PAYSTACK_SECRET_KEY").expect("PAYSTACK_SECRET_KEY must be set");

    let db = PgPoolOptions::new()
        .max_connections(10)
        .connect(&database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    sqlx::migrate!("./migrations")
        .run(&db)
        .await
        .expect("Failed to run migrations");

    let app_state = AppState {
        db,
        http_client: Client::new(),
        jwt_secret,
        paystack_secret,
    };

    let app = Router::new()
        .route("/api/auth/signup", post(signup))
        .route("/api/auth/login", post(login))
        .route("/api/profile", get(get_profile))
        .route("/api/products", get(list_products).post(create_product))
        .route("/api/orders", get(get_my_orders).post(checkout))
        .route("/api/webhooks/paystack", post(paystack_webhook))
        .with_state(app_state);

    let listener = TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Rust-Shop API running on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}

