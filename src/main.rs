use anyhow::Result;
use clap::{Parser, Subcommand};

mod create;
mod list;
mod model;

#[derive(Debug, Subcommand)]
pub enum Commands {
    Create(create::CreateArgs),
    List(list::ListArgs),
}

#[derive(Debug, Parser)]
#[clap(subcommand_required = true)]
struct App {
    #[clap(subcommand)]
    pub command: Commands,
}

#[tokio::main]
async fn main() -> Result<()> {
    let app = App::parse();
    match app.command {
        Commands::Create(args) => create::handle_create_command(args),
        Commands::List(args) => list::handle_list_command(args),
    }
}
