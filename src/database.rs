use crate::{
    book::Book,
    config::{BOOK_ADD, BOOK_CREATE, BOOK_DELETE, DATABASE_RESET, DATABASE_URL},
};
use sqlx::{Pool, Postgres, postgres::PgPoolOptions, query};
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
    pub fn new(pool: Pool<Postgres>) -> Self {
        Self { pool }
    }
    pub async fn migrate(&self) -> Result<(), Box<dyn Error>> {
        query(BOOK_CREATE).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn clear_database(&self) -> Result<(), Box<dyn Error>> {
        query(DATABASE_RESET).execute(&self.pool).await?;
        Ok(())
    }
    pub async fn add_book(&self, book: &Book) -> Result<(), Box<dyn Error>> {
        query(BOOK_ADD)
            .bind(book.name.clone())
            .bind(book.category.clone())
            .bind(book.author.clone())
            .bind(i32::from(book.rating))
            .bind(book.finished)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
    pub async fn delete_book(&self, book_name: &str) -> Result<(), Box<dyn Error>> {
        query(BOOK_DELETE)
            .bind(book_name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
    pub async fn default() -> Result<Self, Box<dyn Error>> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(DATABASE_URL)
            .await?;

        Ok(Self::new(pool))
    }
}
