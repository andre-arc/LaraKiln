mod audit;
mod feasibility;
mod manifest;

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
    /// Write PORTING.md: the porting checklist in dependency order (keeps ticked items).
    Manifest {
        #[arg(default_value = "inventory.json")]
        inventory: PathBuf,
        /// Where to write the checklist. Never inside the PHP app.
        #[arg(long, default_value = "PORTING.md")]
        out: PathBuf,
    },
}

fn main() -> ExitCode {
    let result = match Cli::parse().command {
        Command::Audit { app, out, php } => audit::run(&app, &out, &php),
        Command::Feasibility { inventory } => feasibility::run(&inventory),
        Command::Manifest { inventory, out } => manifest::run(&inventory, &out),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("larakiln: {e}");
            ExitCode::FAILURE
        }
    }
}
