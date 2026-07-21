use sqlx::SqlitePool;
use crate::models::{Product, CreateProduct, CreateCategory, Category};

pub async fn create_category(pool: &SqlitePool, payload: &CreateCategory) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        r#"INSERT INTO categories (name) VALUES (?)"#,
    )
    .bind(&payload.name)
    .execute(pool)
    .await?;

    Ok(result.last_insert_rowid())
}

pub async fn get_all_categories(pool: &SqlitePool) -> Result<Vec<Category>, sqlx::Error> {
    sqlx::query_as::<_, Category>(
        r#"SELECT id, name FROM categories"#
    )
    .fetch_all(pool)
    .await
}

pub async fn get_all_products(pool: &SqlitePool) -> Result<Vec<Product>, sqlx::Error> {
    sqlx::query_as::<_, Product>(
        r#"SELECT id, name, category_id, price, stock FROM products"#
    )
    .fetch_all(pool)
    .await
}

pub async fn create_product(pool: &SqlitePool, payload: &CreateProduct) -> Result<i64, sqlx::Error> {
    let result = sqlx::query(
        r#"INSERT INTO products (name, category_id, price, stock) VALUES (?, ?, ?, ?)"#,
    )
    .bind(&payload.name)
    .bind(&payload.category_id)
    .bind(&payload.price)
    .bind(&payload.stock)
    .execute(pool)
    .await?;

    Ok(result.last_insert_rowid())
}

pub async fn update_stock(pool: &SqlitePool, id: i64, amount: i64) -> Result<u64, sqlx::Error> {
    let result = sqlx::query(
        r#"UPDATE products SET stock = stock + ? WHERE id = ?"#,
    )
    .bind(amount)
    .bind(id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}
