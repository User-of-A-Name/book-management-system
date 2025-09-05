use crate::cli::CliArguments;
use sqlx::{Row as _, postgres::PgRow};

#[derive(Debug, Clone)]
pub struct Book {
    pub author: String,
    pub category: String,
    pub finished: bool,
    pub name: String,
    pub rating: u8,
}
impl Book {
    pub fn from_query(query: Vec<PgRow>) -> Vec<Self> {
        let mut books: Vec<Self> = Vec::with_capacity(query.len());
        for book in query {
            let name: String = book.get("name");
            let category: String = book.get("category");
            let author: String = book.get("author");
            let rating: i32 = book.get("rating");
            let rating: u8 = rating.try_into().unwrap();
            let finished: bool = book.get("finished");
            books.push(Self {
                author,
                category,
                finished,
                name,
                rating,
            });
        }
        books
    }
    pub fn from_cli_args(args: &CliArguments) -> Option<Self> {
        match args.clone() {
            CliArguments::Add {
                name,
                category,
                author,
                rating,
                finished,
            }
            | CliArguments::Mutate {
                name,
                category,
                author,
                rating,
                finished,
                ..
            } => Some(Self {
                author,
                category,
                finished,
                name,
                rating,
            }),
            _ => None,
        }
    }
}
