#![allow(dead_code)]
mod book;
mod cli;
mod config;
mod database;

use std::error::Error;

use book::Book;
use clap::Parser;
use cli::CliArguments;
use config::DATABASE_URL;
use database::DatabaseManager;
use sqlx::postgres::PgPoolOptions;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(DATABASE_URL)
        .await?;
    let database_manager = DatabaseManager::new(pool).await;
    database_manager.migrate().await?;

    let cli_args = CliArguments::parse();

    let book = Book::from_cli_args(&cli_args).await;
    if let CliArguments::Clear = cli_args {
        database_manager.clear_database().await?;
    }

    if book.is_some() {
        println!("{:#?}", book.unwrap());
    }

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
