#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "onlyoffice-sheet", about = "SigmaOS OnlyOffice spreadsheet")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("onlyoffice-sheet: no entries configured."),
        Commands::Status => println!("onlyoffice-sheet: ready."),
    }
}
