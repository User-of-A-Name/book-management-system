#![allow(dead_code)]
mod book;
mod cli;
mod config;

use std::error::Error;

use book::Book;
use clap::Parser;
use cli::CliArguments;
use config::*;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let _cli_args = CliArguments::parse();
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(DATABASE_URL)
        .await?;
    Book::migrate(pool).await?;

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
