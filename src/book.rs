use std::error::Error;

use crate::{cli::CliArguments, config::BOOK_CREATE};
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
        query(BOOK_CREATE).execute(&pool).await?;
        Ok(())
    }
    pub async fn from_cli_args(args: CliArguments) -> Option<Self> {
        match args {
            CliArguments::Add {
                name,
                category,
                author,
                rating,
                finished,
            } => Some(Self {
                name,
                category,
                author,
                rating,
                finished,
            }),
            CliArguments::Mutate {
                name,
                category,
                author,
                rating,
                finished,
                ..
            } => Some(Self {
                name,
                category,
                author,
                rating,
                finished,
            }),
            _ => None,
        }
    }
}
