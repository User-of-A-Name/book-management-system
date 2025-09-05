use crate::config::{BOOK_CREATE, DATABASE_RESET};
use sqlx::{Pool, Postgres, query};
use std::error::Error;
pub struct DatabaseManager {
    pool: Pool<Postgres>,
}

impl From<Pool<Postgres>> for DatabaseManager {
    fn from(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }
}

impl DatabaseManager {
    pub async fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }
    pub async fn clear_database(&self) -> Result<(), Box<dyn Error>> {
        query(DATABASE_RESET).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn migrate(&self) -> Result<(), Box<dyn Error>> {
        query(BOOK_CREATE).execute(&self.pool).await?;
        Ok(())
    }
}
