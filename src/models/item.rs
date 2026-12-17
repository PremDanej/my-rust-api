use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Item {
    pub id: i64,
    pub name: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateItemReq {
    pub name: String,
}

#[derive(Debug, Serialize)]
pub struct ItemResponse {
    pub data: Vec<Item>,
}