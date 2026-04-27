// src\handlers.rs
use axum::{extract::{State, Path}, http::StatusCode, Json};
use sqlx::SqlitePool;
use crate::{models::{CreateProduct, Product, UpdateStock, CreateCategory, Category}, repository};


pub async fn list_categories(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<Category>>, (StatusCode, String)> {
    let categories = repository::get_all_categories(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(categories))
}


pub async fn add_category(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateCategory>,
) -> Result<(StatusCode, Json<i64>), (StatusCode, String)> {
    match repository::create_category(&pool, &payload).await {
        Ok(id) => Ok((StatusCode::CREATED, Json(id))),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

pub async fn list_products(
    State(pool): State<SqlitePool>,
) -> Result<Json<Vec<Product>>, (StatusCode, String)> {
    let products = repository::get_all_products(&pool)
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))?;
    
    Ok(Json(products))
}

pub async fn add_product(
    State(pool): State<SqlitePool>,
    Json(payload): Json<CreateProduct>,
) -> Result<(StatusCode, Json<i64>), (StatusCode, String)> {
    match repository::create_product(&pool, &payload).await {
        Ok(id) => Ok((StatusCode::CREATED, Json(id))),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}

pub async fn adjust_stock(
    State(pool): State<SqlitePool>,
    Path(id): Path<i64>,
    Json(payload): Json<UpdateStock>,
) -> Result<StatusCode, (StatusCode, String)> {
    match repository::update_stock(&pool, id, payload.amount).await {
        Ok(rows) if rows > 0 => Ok(StatusCode::OK),
        Ok(_) => Err((StatusCode::NOT_FOUND, "Product not found".to_string())),
        Err(e) => Err((StatusCode::INTERNAL_SERVER_ERROR, e.to_string())),
    }
}