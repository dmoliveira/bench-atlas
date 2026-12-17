use anyhow::{Result, ensure};
use bench_atlas::{Access, Cache, Catalog};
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
    /// List all datasets, one phase (p1–p5), native pins or Kaggle competitions
    List {
        #[arg(default_value = "all")]
        selection: String,
        #[arg(long)]
        json: bool,
    },
    /// Print the complete dataset record, including provider steps and results
    Inspect { id: String },
    /// Check local requirements in rank order; --probe also checks remote access
    Access {
        #[arg(default_value = "all")]
        selection: String,
        #[arg(long, default_value = "data")]
        data_dir: PathBuf,
        #[arg(long, default_value_t = bench_atlas::DEFAULT_MAX_MIB)]
        max_mib: u32,
        /// Contact download endpoints; discard the response after a short prefix
        #[arg(long)]
        probe: bool,
        #[arg(long)]
        json: bool,
    },
    /// Fetch pinned files or original account archives. Preview with --dry-run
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
    /// Fetch a bounded development slice in a separate cache
    Sample {
        /// ID or all to visit the named slices in rank order
        #[arg(default_value = "higgs")]
        selection: String,
        #[arg(long, default_value = "data")]
        data_dir: PathBuf,
        #[arg(long, default_value_t = bench_atlas::DEFAULT_MAX_MIB)]
        max_mib: u32,
        #[arg(long, conflicts_with = "offline")]
        dry_run: bool,
        /// Require the checked sample files on disk; no writes or network
        #[arg(long)]
        offline: bool,
        #[arg(long)]
        json: bool,
    },
    /// Check the House Prices archive and export its labelled CSV for the Python reference
    AmesTrain {
        #[arg(long, default_value = "data")]
        data_dir: PathBuf,
    },
    /// Count raw records and classes inside verified text and vision archives
    Inventory(tables::Inventory),
    /// Prepare train/test CSVs, source IDs, schema and aggregate profile offline
    Prepare(tables::Tables),
    /// Compute aggregate split and target statistics from the verified cache
    Profile(tables::Tables),
    /// Fit fixed Rust baselines on verified splits or the full Digits clustering set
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
    /// Dataset ID, phase (p1–p5), native, kaggle or all
    selection: String,
    /// Cache root
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    /// Concurrent workloads (1–8)
    #[arg(short, long, default_value_t = 1, value_parser = clap::value_parser!(u8).range(1..=8))]
    jobs: u8,
    /// One machine-readable record per line
    #[arg(long)]
    json: bool,
}

fn show_access(record: &Access, json: bool) -> Result<()> {
    if json {
        println!("{}", serde_json::to_string(record)?);
    } else {
        let size = record.bytes.map(|n| format!("{n} B")).unwrap_or_default();
        let cap = record
            .bytes
            .filter(|n| *n > record.max_bytes && record.remaining_bytes != Some(0))
            .map(|n| format!(" · MAX_MIB={}", n.div_ceil(1 << 20)))
            .unwrap_or_default();
        println!(
            "{:02} {:12} {:9} {:12} {size}{cap}",
            record.rank, record.id, record.method, record.status
        );
        if !record.hint.is_empty() {
            println!("   {}", record.hint);
        }
        if record.method != "pinned" {
            println!("   {}", record.terms);
        }
    }
    Ok(())
}

fn run(batch: Batch, offline: bool, dry_run: bool, max_mib: u32) -> Result<()> {
    let cache = Cache::new(&batch.data_dir)?.with_max_bytes(u64::from(max_mib) * 1024 * 1024);
    let items = cache.catalog().select(&batch.selection)?;
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(batch.jobs.into())
        .build()?;
    let failed: usize = pool.install(|| {
        items
            .par_iter()
            .map(|item| -> Result<()> {
                let id = &item.info.id;
                if dry_run {
                    if item.native.is_none() {
                        return show_access(&cache.access(id, false)?, batch.json);
                    }
                    let plan = cache.plan(id)?;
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
            .zip(items.par_iter())
            .map(|(result, item)| match result {
                Ok(()) => 0,
                Err(err) => {
                    eprintln!("FAIL {:12} {err:#}", item.info.id);
                    1
                }
            })
            .sum()
    });
    ensure!(
        failed == 0,
        "{failed} of {} selected sources failed",
        items.len()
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
        Command::Access {
            selection,
            data_dir,
            max_mib,
            probe,
            json,
        } => {
            let cache = Cache::new(data_dir)?.with_max_bytes(u64::from(max_mib) * 1024 * 1024);
            let mut blocked = 0;
            let items = cache.catalog().select(&selection)?;
            let mut remaining = 0;
            let mut above = 0;
            let mut unknown = 0;
            for item in &items {
                let id = &item.info.id;
                match cache.access(id, probe) {
                    Ok(entry) => {
                        if probe && !matches!(entry.status, "reachable" | "local ZIP") {
                            blocked += 1;
                        }
                        if let Some(bytes) = entry.remaining_bytes {
                            remaining += bytes;
                            above += usize::from(
                                bytes > 0 && entry.bytes.is_some_and(|n| n > entry.max_bytes),
                            );
                        } else {
                            unknown += 1;
                        }
                        show_access(&entry, json)?;
                    }
                    Err(e) => {
                        blocked += 1;
                        unknown += 1;
                        if json {
                            println!(
                                "{}",
                                serde_json::json!({
                                    "rank": item.download.rank, "id": id, "status": "failed",
                                    "hint": format!("{e:#}")
                                })
                            );
                        } else {
                            eprintln!("{:02} {id:12} FAIL {e:#}", item.download.rank);
                        }
                    }
                }
            }
            if !json && items.len() > 1 {
                let available = cache.available_bytes()?;
                println!(
                    "{} workloads · {unknown} unknown sizes · {above} over the per-dataset limit",
                    items.len()
                );
                println!(
                    "Storage before extraction: {:.2} GB of known missing files · {:.2} GB available after reserve",
                    remaining as f64 / 1e9,
                    available as f64 / 1e9
                );
                if remaining > available {
                    println!(
                        "Known files exceed available space. Select a larger cache with --data-dir or DATA_DIR."
                    );
                }
            }
            ensure!(blocked == 0, "{blocked} access checks blocked");
        }
        Command::Download {
            batch,
            offline,
            dry_run,
            max_mib,
        } => run(batch, offline, dry_run, max_mib)?,
        Command::Verify(batch) => run(batch, true, false, 0)?,
        Command::Sample {
            selection,
            data_dir,
            max_mib,
            dry_run,
            offline,
            json,
        } => {
            let cache = Cache::new(data_dir)?.with_max_bytes(u64::from(max_mib) * 1024 * 1024);
            let mut count = 0;
            let mut failures = 0;
            for dataset in cache.catalog().select(&selection)? {
                if !dataset.native.as_ref().is_some_and(|s| s.sample.is_some()) {
                    continue;
                }
                count += 1;
                let id = &dataset.info.id;
                let result = if dry_run {
                    cache.sample_plan(id)
                } else if offline {
                    cache.verify_sample(id)
                } else {
                    cache.download_sample(id)
                };
                match result {
                    Ok(plan) if json => println!("{}", serde_json::to_string(&plan)?),
                    Ok(plan) => {
                        let state = if dry_run { "PLAN" } else { "OK  " };
                        println!(
                            "{state} {id:8} {} · {} B input · {} B output · {}",
                            plan.sample.name,
                            plan.sample.bytes,
                            plan.output_bytes,
                            plan.directory.display()
                        );
                        println!("     {}\n     {}", plan.sample.description, plan.terms);
                    }
                    Err(err) => {
                        failures += 1;
                        eprintln!("FAIL {id:8} {err:#}");
                    }
                }
            }
            ensure!(
                count > 0,
                "no development samples in this selection; try atlas sample all --dry-run"
            );
            ensure!(failures == 0, "{failures} of {count} samples failed");
        }
        Command::AmesTrain { data_dir } => {
            let output = Cache::new(data_dir)?.export_ames_train()?;
            println!(
                "OK   ames · 1,460 labelled rows · 79 predictors · {}",
                output.display()
            );
        }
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
