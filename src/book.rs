use crate::cli::CliArguments;

#[derive(Debug, Clone)]
pub struct Book {
    pub author: String,
    pub category: String,
    pub finished: bool,
    pub name: String,
    pub rating: u8,
}
impl Book {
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
            CliArguments::Delete{ .. } | CliArguments::List{ .. } | CliArguments::Clear => None,
        }
    }
}
