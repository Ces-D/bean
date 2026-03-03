use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Debug, Subcommand)]
pub enum ListCommand {
    #[clap(about = "List all categories")]
    Category,
}

#[derive(Debug, Parser)]
pub struct ListArgs {
    #[clap(subcommand)]
    pub command: ListCommand,
}

pub fn handle_list_command(args: ListArgs) -> Result<()> {
    match args.command {
        ListCommand::Category => {
            let store_path = crate::model::store_location();
            for entry in store_path.read_dir().expect("Failed to read directory") {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() {
                    if let Some(extension) = path.extension() {
                        if extension == "txt" {
                            println!("{:?}", path.file_stem().unwrap_or_default().display())
                        }
                    }
                }
            }
            Ok(())
        }
    }
}
