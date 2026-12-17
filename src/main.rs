use anyhow::Result;
use bench_atlas::Catalog;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "atlas",
    version,
    about = "Bench Atlas · reproducible ML datasets"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// List all datasets, one phase (p1–p5) or the native download queue
    List {
        #[arg(default_value = "all")]
        selection: String,
        #[arg(long)]
        json: bool,
    },
    /// Print the complete dataset record, including provider steps and results
    Inspect { id: String },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let catalog = Catalog::load()?;
    match cli.command {
        Command::List { selection, json } => {
            let items = catalog.select(&selection)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&items)?);
            } else {
                for d in items {
                    let access = match &d.native {
                        Some(source) => format!("Rust · {} B", source.bytes()),
                        None => d.download.access.clone(),
                    };
                    println!(
                        "{:02}  {}  {:12} {:32} {:22} {}",
                        d.download.rank, d.phase, d.info.id, d.info.name, d.info.task, access
                    );
                }
            }
        }
        Command::Inspect { id } => println!("{}", serde_json::to_string_pretty(catalog.get(&id)?)?),
    }
    Ok(())
}
