mod cli;
use clap::Parser;
use cli::CliArguments;
fn main() {
    let cli_args = CliArguments::parse();
    println!("Args:\n{:#?}", cli_args);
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
