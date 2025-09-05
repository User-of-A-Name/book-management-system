#![warn(
    clippy::all,
    clippy::restriction,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo
)]
#![allow(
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
use database::DatabaseManager;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let database_manager = DatabaseManager::default().await?;
    database_manager.migrate().await?;

    let cli_args = CliArguments::parse();

    match cli_args {
        CliArguments::Clear => database_manager.clear_database().await?,
        CliArguments::Add { .. } => {
            let book = Book::from_cli_args(&cli_args);
            database_manager.add_book(book.as_ref().unwrap()).await?;
        }
        CliArguments::Delete { name } => database_manager.delete_book(&name).await?,
        CliArguments::List { verbose, limit } => {
            database_manager.list_books(verbose, limit).await?;
        }
        CliArguments::Mutate {
            mutate_book_name,
            name,
            category,
            author,
            rating,
            finished,
        } => {
            database_manager
                .mutate_book(mutate_book_name, name, category, author, rating, finished)
                .await?;
        }
        _ => {}
    }

    Ok(())
}
/*
Development Commands

Move executable:
Windows: del book.exe && move target/debug/book.exe book.ex
Mac/Linux: rm book && mv target/debug/book book
*/
