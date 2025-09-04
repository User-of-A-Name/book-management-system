use std::error::Error;

use crate::config::*;
use sqlx::{Pool, Postgres, Row, postgres::PgRow, query};

#[derive(Debug)]
pub struct Book {
    name: String,
    category: String,
    author: String,
    rating: u8,
    finished: bool,
}
impl Book {
    pub async fn from_query(query: Vec<PgRow>) -> Vec<Self> {
        let mut books: Vec<Self> = Vec::with_capacity(query.len());
        for book in query {
            let name: String = book.get("name");
            let category: String = book.get("category");
            let author: String = book.get("author");
            let rating: i32 = book.get("rating");
            let rating: u8 = rating as u8;
            let finished: bool = book.get("finished");
            books.push(Self {
                name,
                category,
                author,
                rating,
                finished,
            });
        }
        books
    }
    pub async fn migrate(pool: Pool<Postgres>) -> Result<(), Box<dyn Error>> {
        query(BOOK_RESET).execute(&pool).await?;
        query(BOOK_CREATE).execute(&pool).await?;
        Ok(())
    }
}
