use axum::{routing::{get, post, put}, Router};
use sqlx::sqlite::SqlitePoolOptions;
use std::net::SocketAddr;
use dotenvy::dotenv;

mod models;
mod repository;
mod handlers;

#[tokio::main]
async fn main() {
    dotenv().ok();
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .expect("Failed to create pool");

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE
        )"#,
    )
    .execute(&pool)
    .await
    .expect("Failed to create categories table");

    sqlx::query(
        r#"CREATE TABLE IF NOT EXISTS products (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            category_id INTEGER,
            price REAL NOT NULL,
            stock INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (category_id) REFERENCES categories(id)
        )"#,
    )
    .execute(&pool)
    .await
    .expect("Failed to create products table");

    seed_data(&pool).await;

    let app = Router::new()
        .route("/products", get(handlers::list_products))
        .route("/products", post(handlers::add_product))
        .route("/products/{id}/stock", put(handlers::adjust_stock))
        .route("/categories", get(handlers::list_categories))
        .route("/categories", post(handlers::add_category))
        .with_state(pool);

    let port: u16 = std::env::var("PORT")
        .unwrap_or_else(|_| "3123".to_string())
        .parse()
        .expect("PORT must be a valid u16");
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("Server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn seed_data(pool: &sqlx::SqlitePool) {
    sqlx::query(
        r#"INSERT OR IGNORE INTO categories (id, name) VALUES (1, 'Electronics')"#,
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT OR IGNORE INTO categories (id, name) VALUES (2, 'Books')"#,
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT OR IGNORE INTO categories (id, name) VALUES (3, 'Clothing')"#,
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT OR IGNORE INTO products (id, name, category_id, price, stock) VALUES (1, 'Laptop', 1, 999.99, 10)"#,
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT OR IGNORE INTO products (id, name, category_id, price, stock) VALUES (2, 'Smartphone', 1, 699.99, 25)"#,
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT OR IGNORE INTO products (id, name, category_id, price, stock) VALUES (3, 'Rust Programming Book', 2, 49.99, 50)"#,
    )
    .execute(pool)
    .await
    .unwrap();

    sqlx::query(
        r#"INSERT OR IGNORE INTO products (id, name, category_id, price, stock) VALUES (4, 'T-Shirt', 3, 19.99, 100)"#,
    )
    .execute(pool)
    .await
    .unwrap();

    println!("Seed data initialized");
}
