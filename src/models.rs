// src\models.rs
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub category_id: Option<i64>,
    pub price: f64,
    pub stock: i64,
}

#[derive(Deserialize)]
pub struct CreateProduct {
    pub name: String,
    pub category_id: Option<i64>,
    pub price: f64,
    pub stock: i64,
}

#[derive(Deserialize)]
pub struct UpdateStock {
    pub amount: i64, // Positive to add stock, negative to subtract
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Category {
    pub id: i64,
    pub name: String,
}

#[derive(Deserialize)]
pub struct CreateCategory {
    pub name: String,
}