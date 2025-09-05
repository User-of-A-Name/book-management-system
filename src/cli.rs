use clap::{Parser, value_parser};

#[derive(Parser, Debug, Clone)]
pub enum CliArguments {
    Add {
        name: String,
        #[arg(short, long)]
        category: String,
        #[arg(short, long)]
        author: String,
        #[arg(short, long, value_parser = value_parser!(u8).range(0..11))]
        rating: u8,
        #[arg(short, long)]
        finished: bool,
    },
    Delete {
        name: String,
    },
    Mutate {
        mutate_book_name: String,
        #[arg(short, long)]
        name: String,
        #[arg(short, long)]
        category: String,
        #[arg(short, long)]
        author: String,
        #[arg(short, long, value_parser = value_parser!(u8).range(0..11))]
        rating: u8,
        #[arg(short, long)]
        finished: bool,
    },
    List {
        #[arg(short, long)]
        detailed: bool,
        #[arg(short, long)]
        group_by_category: bool,
        #[arg(short, long)]
        sort_by_preference: bool,
        #[arg(short, long)]
        limit: Option<u64>,
    },
    Find {
        #[arg(short, long)]
        name: Option<String>,
        #[arg(short, long)]
        category: Option<String>,
        #[arg(short, long)]
        author: Option<String>,
        #[arg(short, long, value_parser = value_parser!(u8).range(0..11))]
        rating: Option<u8>,
        #[arg(short, long)]
        is_read: bool,
    },
    Clear,
}
