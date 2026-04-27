// src\main.rs
use axum::{routing::{get, post, put}, Router};
use sqlx::sqlite::SqlitePoolOptions;
use std::net::SocketAddr;
use dotenvy::dotenv;

mod models;
mod repository;
mod handlers;

#[tokio::main]
async fn main() {
    // Load environment variables from .env
    dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    // Initialize the database connection pool
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    // Build the application routing
    let app = Router::new()
        .route("/products", get(handlers::list_products))
        .route("/products", post(handlers::add_product))
        .route("/products/:id/stock", put(handlers::adjust_stock))
        .route("/categories", get(handlers::list_categories))
        .route("/categories", post(handlers::add_category))
        .with_state(pool); // Inject the DB pool into the application state

    // Start the server
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Server running on http://{}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}