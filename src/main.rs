#![warn(
    clippy::all,
    clippy::restriction,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo
)]
#![allow(
    dead_code,
    clippy::missing_docs_in_private_items,
    clippy::question_mark_used,
    clippy::std_instead_of_core,
    clippy::cargo_common_metadata,
    clippy::blanket_clippy_restriction_lints,
    clippy::print_stdout,
    clippy::use_debug,
    clippy::implicit_return,
    clippy::unwrap_used,
    clippy::arbitrary_source_item_ordering,
    clippy::single_call_fn,
    clippy::allow_attributes_without_reason,
    clippy::missing_const_for_fn,
    clippy::shadow_reuse,
    clippy::wildcard_enum_match_arm
)]
mod book;
mod cli;
mod config;
mod database;

use std::error::Error;

use book::Book;
use clap::Parser as _;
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
    let database_manager = DatabaseManager::new(pool);
    database_manager.migrate().await?;

    let cli_args = CliArguments::parse();

    match cli_args {
        CliArguments::Clear => database_manager.clear_database().await?,
        CliArguments::Add { .. } => {
            let book = Book::from_cli_args(&cli_args);
            database_manager.add_book(book.as_ref().unwrap()).await?;
        }
        CliArguments::Delete { name } => database_manager.delete_book(&name).await?,
        _ => {}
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
echo "----------------------------------------------------" &&
./book find -h &&
echo "----------------------------------------------------" &&
./book clear -h  
*/
