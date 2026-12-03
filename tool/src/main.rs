mod audit;
mod feasibility;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

/// Port Laravel PHP apps to Laravel Rust.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Inventory a Laravel PHP app (read-only) into inventory.json.
    Audit {
        /// Path to the Laravel PHP app.
        app: PathBuf,
        /// Where to write the inventory. Never inside the PHP app.
        #[arg(long, default_value = "inventory.json")]
        out: PathBuf,
        /// Command that runs PHP in the app directory, e.g. "php" or
        /// "docker run --rm -v $PWD:/app -w /app php:8.3-cli php".
        #[arg(long, default_value = "php")]
        php: String,
    },
    /// Score every inventory item green / yellow / red and print the report.
    Feasibility {
        #[arg(default_value = "inventory.json")]
        inventory: PathBuf,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Audit { app, out, php } => audit::run(&app, &out, &php),
        Command::Feasibility { inventory } => feasibility::run(&inventory),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("laraoxide: {e}");
            ExitCode::FAILURE
        }
    }
}
