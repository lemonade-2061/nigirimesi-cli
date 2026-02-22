mod models;
mod storage;
use crate::models::Priority;
use crate::models::TodoList;
use anyhow::Result;
use clap::{Parser, Subcommand};
use uuid::Uuid;

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Add { title: String },
    List,
    Done { id: String },
    Remove { id: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut todolist = storage::load().unwrap_or_else(|e| {
        println!("load error: {}", e);
        TodoList::new()
    });

    match cli.command {
        Commands::Add { title } => {
            todolist.add_todo(title, Priority::Medium);
            storage::save(&todolist)?;
            Ok(())
        }
        Commands::List => {
            for item in todolist.lis() {
                println!("{} | {} | 完了: {}", item.id, item.title, item.completed);
            }
            Ok(())
        }
        Commands::Done { id } => {
            let uuid = Uuid::parse_str(&id)?;
            todolist.complete_todo(uuid);
            storage::save(&todolist)?;
            Ok(())
        }
        Commands::Remove { id } => {
            let uuid = Uuid::parse_str(&id)?;
            todolist.remove_todo(uuid);
            storage::save(&todolist)?;
            Ok(())
        }
    }
}
