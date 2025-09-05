use crate::{
    book::Book,
    config::{
        BOOK_ADD, BOOK_CREATE, BOOK_DELETE, BOOK_LIST, BOOK_MUTATE, DATABASE_RESET, DATABASE_URL,
    },
};
use sqlx::{Pool, Postgres, Row as _, postgres::PgPoolOptions, query};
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
    pub async fn default() -> Result<Self, Box<dyn Error>> {
        let pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(DATABASE_URL)
            .await?;

        Ok(Self::new(pool))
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
    pub async fn list_books(
        &self,
        verbose: bool,
        limit: Option<u32>,
    ) -> Result<(), Box<dyn Error>> {
        let mut books = query(BOOK_LIST).fetch_all(&self.pool).await?;
        if limit.is_some() {
            #[expect(clippy::unnecessary_unwrap)]
            books.truncate(limit.unwrap().try_into().unwrap());
        }

        for book in books {
            let name: String = book.get("name");
            if verbose {
                let category: String = book.get("category");
                let author: String = book.get("author");
                let rating: i32 = book.get("rating");
                let rating: u8 = rating.try_into().unwrap();
                let finished: bool = book.get("finished");
                println!(
                    "{name}\n  category: {category},\n  author: {author},\n  rating: {rating},\n  finished: {finished}\n"
                );
            } else {
                println!("{name}");
            }
        }
        Ok(())
    }
    pub async fn mutate_book(
        &self,
        mutate_book_name: String,
        name: String,
        category: String,
        author: String,
        rating: u8,
        finished: bool,
    ) -> Result<(), Box<dyn Error>> {
        query(BOOK_MUTATE)
            .bind(name)
            .bind(category)
            .bind(author)
            .bind(i32::from(rating))
            .bind(finished)
            .bind(mutate_book_name)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
