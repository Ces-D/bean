use crate::model::{self, Category, DataRow};
use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use std::io::Write;

#[derive(Debug, Subcommand)]
pub enum CreateCommand {
    #[clap(about = "Create a new category")]
    Category {
        #[clap(help = "Name of the category. Should be unique")]
        name: String,
    },
    #[clap(about = "Append an entry to the category journal")]
    Entry {
        #[clap(help = "The entry message")]
        message: String,
        #[clap(
            short,
            long,
            help = "Name of the category the entry belongs to. Defaults to Category default"
        )]
        category: Option<String>,
    },
}

#[derive(Debug, Parser)]
pub struct CreateArgs {
    #[clap(subcommand)]
    pub command: CreateCommand,
}

pub fn handle_create_command(args: CreateArgs) -> Result<()> {
    match args.command {
        CreateCommand::Category { name } => {
            let _ = create_non_exist_category(Some(name))?;
            Ok(())
        }
        CreateCommand::Entry { message, category } => {
            let c = create_non_exist_category(category)?;
            let data = DataRow::new(message);
            let mut file = std::fs::File::options()
                .append(true)
                .open(c.full_path())
                .with_context(|| "Unable to open file in append mode")?;
            writeln!(file, "{data}").with_context(|| "Unable to append data to category file")?;
            println!("Message appended to category: {}", c.name());
            Ok(())
        }
    }
}

/// Handler that creates either the designated category or the default
/// If the category file exists then succeed
fn create_non_exist_category(name: Option<String>) -> Result<Category> {
    let category = name.map(|v| model::Category::new(v)).unwrap_or_default();
    if category.full_path().exists() {
        return Ok(category);
    } else {
        match std::fs::File::create_new(category.full_path()) {
            Ok(_) => {
                println!(
                    "Created category {:?} at {:?}",
                    category.name(),
                    category.full_path().display()
                );
                Ok(category)
            }
            Err(e) => Err(anyhow::anyhow!(
                "Failed to create new file: {:?}",
                e.to_string()
            )),
        }
    }
}
