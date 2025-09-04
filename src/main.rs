#![allow(dead_code)]
mod book;
mod cli;

use book::Book;
use clap::Parser;
use cli::CliArguments;
use sqlx::{postgres::PgPoolOptions, query};
use std::error::Error;
const DATABASE_URL: &str = "postgresql://postgres:2012@localhost:5432/postgres";
const BOOK_SQL_RESET: &str = "drop table books";
const BOOK_SQL_CREATE: &str = "
create table if not exists books (
    name varchar(255) primary key not null,
    category varchar(255) not null,
    author varchar(255) not null,
    rating integer not null check(rating >= 0 and rating <= 10),
    finished boolean not null
);";
#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let cli_args = CliArguments::parse();
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(DATABASE_URL)
        .await?;

    query(BOOK_SQL_RESET).execute(&pool).await?;
    query(BOOK_SQL_CREATE).execute(&pool).await?;

    Ok(())
}

/*
Development Commands (Powershell Only)

Move EXE:
del book.exe && move target/debug/book.exe book.exe

Print All Helps:
echo "----------------------------------------------------" &&
./book -h &&
echo "----------------------------------------------------" &&
./book add -h &&
echo "----------------------------------------------------" &&
./book delete -h &&
echo "----------------------------------------------------" &&
./book mutate -h &&
echo "----------------------------------------------------" &&
./book list -h &&
echo "----------------------------------------------------"
*/
