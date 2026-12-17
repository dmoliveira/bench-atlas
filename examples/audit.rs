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
    let mut missing_external = Vec::new();
    let mut local = 0;
    let mut samples = 0;
    let mut sample_bytes = 0;
    let mut failed = 0;
    for d in &selected {
        if d.native.is_none() {
            let id = &d.info.id;
            // Private archives have no reference data in the repository.
            // Check existing receipts, or require them for a direct request.
            if selected.len() == 1
                || args.selection == "kaggle"
                || cache.raw_directory(id)?.try_exists()?
            {
                match cache.verify(id) {
                    Ok(r) => {
                        local += 1;
                        totals.files += r.files.len();
                        totals.bytes += r.files.iter().map(|f| f.bytes).sum::<u64>();
                        println!(
                            "PASS {id:12} {} B · local SHA-256 receipt",
                            r.files[0].bytes
                        );
                    }
                    Err(e) => {
                        failed += 1;
                        eprintln!("FAIL {id}: {e:#}");
                    }
                }
            } else {
                missing_external.push(id.as_str());
            }
            continue;
        }
        // A valid development slice never substitutes for a full download.
        let id = &d.info.id;
        if d.native.as_ref().is_some_and(|s| s.sample.is_some())
            && cache.sample_plan(id)?.directory.try_exists()?
        {
            match cache.verify_sample(id) {
                Ok(plan) => {
                    samples += 1;
                    sample_bytes += plan.output_bytes;
                    println!(
                        "SAMPLE {id:10} {} · {} B",
                        plan.sample.name, plan.output_bytes
                    );
                }
                Err(e) => {
                    eprintln!("FAIL sample {id}: {e:#}");
                    failed += 1;
                }
            }
        }
        // Registry pins can cover very large releases whose complete bytes
        // have not been audited locally. Published full runs remain required.
        if d.download.status == "registry pin"
            && selected.len() > 1
            && !cache.raw_directory(&d.info.id)?.try_exists()?
        {
            missing_external.push(d.info.id.as_str());
            continue;
        }
        if let Err(e) = check(&cache, d, args.reference_dir.as_deref(), &mut totals) {
            failed += 1;
            eprintln!("FAIL {}: {e:#}", d.info.id);
        }
    }
    let checked = selected.len() - missing_external.len();
    if !missing_external.is_empty() {
        println!(
            "No published full run or local cache ({}): {}",
            missing_external.len(),
            missing_external.join(", ")
        );
    }
    ensure!(checked > 0, "no available source in this selection");
    ensure!(failed == 0, "{failed} workload or sample checks failed");
    let pinned = checked - local;
    println!(
        "Verified workloads: {checked} ({pinned} public pins, {local} local receipts) · files: {} · bytes: {}",
        totals.files, totals.bytes
    );
    if samples > 0 {
        println!(
            "Development samples checked separately: {samples} · output bytes: {sample_bytes}"
        );
    }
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
