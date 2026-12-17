use anyhow::{Result, ensure};
use bench_atlas::{Cache, Catalog};
use clap::{Args, Parser, Subcommand};
use rayon::prelude::*;
use std::path::PathBuf;

mod compare;
mod tables;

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
    /// Fetch pinned files. Use --dry-run to preview size, provenance and paths
    Download {
        #[command(flatten)]
        batch: Batch,
        /// Check the cache without contacting providers or writing to disk
        #[arg(long, conflicts_with = "dry_run")]
        offline: bool,
        #[arg(long)]
        dry_run: bool,
        /// Maximum total size of each dataset in MiB
        #[arg(long, default_value_t = bench_atlas::DEFAULT_MAX_MIB)]
        max_mib: u32,
    },
    /// Recompute local SHA-256 digests offline
    Verify(Batch),
    /// Count raw records and classes inside verified text and vision archives
    Inventory(tables::Inventory),
    /// Prepare train/test CSVs, source IDs, schema and aggregate profile offline
    Prepare(tables::Tables),
    /// Compute aggregate split and target statistics from the verified cache
    Profile(tables::Tables),
    /// Fit fixed Rust baselines on verified local datasets and score the held-out rows
    Benchmark(tables::Benchmark),
    /// Compare existing local reference runs to the frozen Linux snapshot
    Compare {
        #[arg(default_value = "p1")]
        selection: String,
        #[arg(long, default_value = "out")]
        results_dir: PathBuf,
        #[arg(long)]
        json: bool,
        /// Return a failure if any score differs
        #[arg(long)]
        exact: bool,
    },
}

#[derive(Args)]
struct Batch {
    /// Dataset ID, phase (p1–p5), native or all
    selection: String,
    /// Cache root
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    /// Concurrent workloads (1–8)
    #[arg(short, long, default_value_t = 3, value_parser = clap::value_parser!(u8).range(1..=8))]
    jobs: u8,
    /// One machine-readable record per line
    #[arg(long)]
    json: bool,
}

fn run(batch: Batch, offline: bool, dry_run: bool, max_mib: u32) -> Result<()> {
    let cache = Cache::new(&batch.data_dir)?.with_max_bytes(u64::from(max_mib) * 1024 * 1024);
    let items = cache.catalog().select(&batch.selection)?;
    let mut ids = Vec::new();
    for item in items {
        if item.native.is_none() && item.info.id != batch.selection {
            eprintln!(
                "SKIP {:12} {} · atlas inspect {}",
                item.info.id, item.download.access, item.info.id
            );
        } else {
            ids.push(item.info.id.as_str());
        }
    }
    ensure!(!ids.is_empty(), "no native sources in selection");
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(batch.jobs.into())
        .build()?;
    let results = pool.install(|| {
        ids.par_iter()
            .map(|&id| -> Result<()> {
                let plan = cache.plan(id)?;
                if dry_run {
                    if batch.json {
                        println!("{}", serde_json::to_string(&plan)?);
                    } else {
                        let limit = if plan.bytes > plan.max_bytes {
                            " · exceeds limit"
                        } else {
                            ""
                        };
                        println!(
                            "PLAN {id:12} {:>10} B · {}{limit}\n     {} · {}",
                            plan.bytes,
                            plan.directory.display(),
                            plan.source.provider,
                            plan.source.terms
                        );
                    }
                } else {
                    let receipt = if offline {
                        cache.verify(id)?
                    } else {
                        cache.download(id)?
                    };
                    if batch.json {
                        println!("{}", serde_json::to_string(&receipt)?);
                    } else {
                        for file in receipt.files {
                            println!(
                                "OK   {id:12} {:>10} B · {:?} · {}",
                                file.bytes,
                                file.state,
                                file.path.display()
                            );
                        }
                    }
                }
                Ok(())
            })
            .collect::<Vec<_>>()
    });
    let mut failed = 0;
    for (id, result) in ids.iter().zip(results) {
        if let Err(err) = result {
            eprintln!("FAIL {id:12} {err:#}");
            failed += 1;
        }
    }
    ensure!(
        failed == 0,
        "{failed} of {} selected sources failed",
        ids.len()
    );
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::List { selection, json } => {
            let catalog = Catalog::load()?;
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
        Command::Inspect { id } => println!(
            "{}",
            serde_json::to_string_pretty(Catalog::load()?.get(&id)?)?
        ),
        Command::Download {
            batch,
            offline,
            dry_run,
            max_mib,
        } => run(batch, offline, dry_run, max_mib)?,
        Command::Verify(batch) => run(batch, true, false, 0)?,
        Command::Inventory(t) => t.run()?,
        Command::Prepare(t) => t.run(true)?,
        Command::Profile(t) => t.run(false)?,
        Command::Benchmark(b) => b.run()?,
        Command::Compare {
            selection,
            results_dir,
            json,
            exact,
        } => compare::run(&selection, &results_dir, json, exact)?,
    }
    Ok(())
}
