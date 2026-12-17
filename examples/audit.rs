//! Rebuild the published evidence from a local cache. Never download, create
//! splits or replace local results. Run `make audit GROUP=bike` from the root.
use anyhow::{Context, Result, ensure};
use bench_atlas::{Cache, Dataset, benchmark, inventory, prepare};
use clap::Parser;
use serde_json::Value;
use std::fs::File;
use std::path::{Path, PathBuf};

#[derive(Parser)]
struct Args {
    /// ID, phase, native, or all
    selection: String,
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    /// Also require the reference CSVs for each paired P1 workload
    #[arg(long)]
    reference_dir: Option<PathBuf>,
}

#[derive(Default)]
struct Totals {
    files: usize,
    bytes: u64,
    inventories: usize,
    records: usize,
    profiles: usize,
    rows: usize,
    exports: usize,
    reference_cells: usize,
    suites: usize,
    models: usize,
    max_delta: f64,
}

// Download time belongs to a specific cache. All other source fields,
// row statistics, label maps, split hashes and overlap checks must agree.
fn comparable(mut profile: Value) -> Result<Value> {
    for input in profile["inputs"]
        .as_array_mut()
        .context("missing profile inputs")?
    {
        input["retrieved_at"] = Value::Null;
    }
    profile
        .as_object_mut()
        .context("missing profile")?
        .remove("reference_check");
    Ok(profile)
}

fn check(
    cache: &Cache,
    d: &Dataset,
    reference_dir: Option<&Path>,
    totals: &mut Totals,
) -> Result<()> {
    let source = d.source()?;
    let id = &d.info.id;
    let stats: Value = serde_json::from_reader(File::open(
        Path::new("docs/datasets").join(id).join("stats.json"),
    )?)?;
    let mut steps = vec![format!("{} B", source.bytes())];
    // Both SDK operations first verify the raw files. For a download-only
    // workload, perform the same offline check explicitly.
    if !inventory::supported(id) && !prepare::supported(d) {
        cache.verify(id)?;
    }
    if inventory::supported(id) {
        let actual = cache.inventory(id)?;
        ensure!(
            serde_json::to_value(&actual)? == stats["source_inventory"],
            "archive inventory differs from published counts or hashes"
        );
        let n: usize = actual.partitions.values().map(|p| p.records).sum();
        totals.inventories += 1;
        totals.records += n;
        steps.push(format!("{n} inventory records"));
    }
    let report = if prepare::supported(d) {
        let data = cache.prepare(id)?;
        let published = &stats["rust_profile"];
        ensure!(
            comparable(serde_json::to_value(data.profile())?)? == comparable(published.clone())?,
            "rebuilt profile or ordered split hashes differ from the report"
        );
        totals.profiles += 1;
        totals.rows += data.profile().rows;
        steps.push(format!("{} prepared rows", data.profile().rows));
        let saved = cache.prepared_path(id)?;
        if saved.try_exists()? {
            data.verify_saved(&saved)?;
            totals.exports += 1;
            steps.push("saved split".into());
        }
        if let Some(root) = reference_dir.filter(|_| d.result.is_some()) {
            let parity = data.compare_csv(root.join(id))?;
            ensure!(
                serde_json::to_value(&parity)? == published["reference_check"],
                "values passed parity but the CSV fingerprints or rounding counts differ from the published Mac run"
            );
            totals.reference_cells += parity.cells;
            steps.push(format!("{} reference cells", parity.cells));
        }
        benchmark::supported(id)
            .then(|| benchmark::run(&data).map(|s| benchmark::Report::Holdout(Box::new(s))))
            .transpose()?
    } else if benchmark::supported(id) {
        Some(cache.benchmark(id)?)
    } else {
        None
    };
    if let Some(report) = report {
        let delta = report.check_snapshot()?;
        totals.suites += 1;
        totals.models += report.model_count();
        totals.max_delta = totals.max_delta.max(delta);
        steps.push(format!("{} refitted models", report.model_count()));
        if let benchmark::Report::Clustering(study) = &report {
            steps.push(format!(
                "{} clustering fits",
                study.seeds * study.restarts * report.model_count()
            ));
        }
    }
    totals.files += source.files.len();
    totals.bytes += source.bytes();
    println!("PASS {id:12} {}", steps.join(" · "));
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    let cache = Cache::new(args.data_dir)?;
    let selected = cache.catalog().select(&args.selection)?;
    let mut totals = Totals::default();
    let mut skipped = Vec::new();
    let mut failed = 0;
    for d in &selected {
        if d.native.is_none() {
            skipped.push(d.info.id.as_str());
            continue;
        }
        if let Err(e) = check(&cache, d, args.reference_dir.as_deref(), &mut totals) {
            failed += 1;
            eprintln!("FAIL {}: {e:#}", d.info.id);
        }
    }
    let pinned = selected.len() - skipped.len();
    if !skipped.is_empty() {
        println!("No native pin ({}): {}", skipped.len(), skipped.join(", "));
    }
    ensure!(pinned > 0, "no pinned source in this selection");
    ensure!(failed == 0, "{failed} of {pinned} pinned workloads failed");
    println!(
        "Verified workloads: {pinned} · files: {} · bytes: {}",
        totals.files, totals.bytes
    );
    if totals.inventories > 0 {
        println!(
            "Source inventories: {} · records: {}",
            totals.inventories, totals.records
        );
    }
    if totals.profiles > 0 {
        println!(
            "Profiles: {} · rows: {} · saved exports checked: {}",
            totals.profiles, totals.rows, totals.exports
        );
    }
    if totals.models > 0 {
        println!(
            "Rust suites: {} · models: {} · max |Δ| {:.3e}",
            totals.suites, totals.models, totals.max_delta
        );
    } else {
        println!("No Rust baselines in this selection");
    }
    if args.reference_dir.is_some() {
        println!(
            "{} reference cells checked against the Mac exports",
            totals.reference_cells
        );
    }
    Ok(())
}
