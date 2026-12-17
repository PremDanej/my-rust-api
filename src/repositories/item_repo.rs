use crate::models::item::Item;
use sqlx::PgPool;

#[derive(Clone)]
pub struct ItemRepositories {
    pool: PgPool,
}

impl ItemRepositories {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn find_all(&self) -> Result<Vec<Item>, sqlx::Error> {
        sqlx::query_as::<_, Item>("SELECT * FROM items ORDER BY id DESC")
            .fetch_all(&self.pool)
            .await
    }

    pub async fn find_by_id(&self, id: i64) -> Result<Item, sqlx::Error> {
        sqlx::query_as::<_, Item>("SELECT * FROM items WHERE id = $1")
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn create_item(&self, name: &str) -> Result<Item, sqlx::Error> {
        sqlx::query_as::<_, Item>("INSERT INTO items (name) VALUES ($1) RETURNING *")
            .bind(name)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn update_item(&self, id: i64, name: &str) -> Result<Item, sqlx::Error> {
        sqlx::query_as::<_, Item>("UPDATE items SET name = $1 WHERE id = $2 RETURNING *")
            .bind(name)
            .bind(id)
            .fetch_one(&self.pool)
            .await
    }

    pub async fn delete_item(&self, id: i64) -> Result<u64, sqlx::Error> {
        let result = sqlx::query("DELETE FROM items WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }
}
