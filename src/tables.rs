use anyhow::{Result, ensure};
use bench_atlas::{Cache, benchmark, inventory, prepare};
use clap::Args;
use serde_json::json;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn write_record(path: &Path, record: &impl serde::Serialize) -> Result<()> {
    let dir = path.parent().expect("record has dataset directory");
    fs::create_dir_all(dir)?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    serde_json::to_writer_pretty(&mut temp, record)?;
    writeln!(temp)?;
    temp.persist(path)?;
    Ok(())
}

#[derive(Args)]
pub struct Inventory {
    /// Dataset ID, phase or all supported source inventories
    selection: String,
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    #[arg(long, default_value = "out")]
    out_dir: PathBuf,
    /// Print one aggregate JSON record per workload
    #[arg(long)]
    json: bool,
    /// Require the same archive, class counts and input overlap as the published inventory
    #[arg(long)]
    check_snapshot: bool,
}

impl Inventory {
    pub fn run(&self) -> Result<()> {
        let cache = Cache::new(&self.data_dir)?;
        let frozen: Vec<serde_json::Value> =
            serde_json::from_str(include_str!("../docs/source-inventories.json"))?;
        let mut attempted = 0;
        let mut failed = 0;
        for d in cache.catalog().select(&self.selection)? {
            let id = &d.info.id;
            if !inventory::supported(id) {
                continue;
            }
            attempted += 1;
            match cache.inventory(id) {
                Ok(report) => {
                    let output = self.out_dir.join(id).join("inventory.json");
                    write_record(&output, &report)?;
                    if self.check_snapshot {
                        let actual = serde_json::to_value(&report)?;
                        if frozen.iter().find(|s| s["id"] == *id) != Some(&actual) {
                            failed += 1;
                            eprintln!(
                                "FAIL {id}: inventory differs from snapshot · {}",
                                output.display()
                            );
                            continue;
                        }
                        eprintln!("PASS {id}: source inventory matched");
                    }
                    if self.json {
                        println!("{}", serde_json::to_string(&report)?);
                    } else {
                        let parts = report
                            .partitions
                            .iter()
                            .map(|(part, counts)| format!("{part}: {}", counts.records))
                            .collect::<Vec<_>>();
                        println!(
                            "OK   {id:12} {} · {} distinct inputs · {}",
                            parts.join(" · "),
                            report.content.distinct_inputs,
                            output.display()
                        );
                        if let Some(hits) = &report.content.overlap {
                            println!(
                                "     Raw test records matching training: {}",
                                hits.test_records_matching_train
                            );
                            if let Some(n) = hits.test_records_matching_unlabelled {
                                println!("     Raw test records matching the unlabelled pool: {n}");
                            }
                        }
                        if let Some(cleaned) = &report.after_cleaning
                            && let Some(hits) = &cleaned.content.overlap
                        {
                            println!(
                                "     After cleaning: {} matches ({} nonblank) · blank posts: {} train, {} test",
                                hits.test_records_matching_train,
                                cleaned.nonblank_test_records_matching_train,
                                cleaned.blank_train,
                                cleaned.blank_test
                            );
                        }
                    }
                }
                Err(e) => {
                    failed += 1;
                    eprintln!("FAIL {id}: {e:#}");
                }
            }
        }
        ensure!(
            attempted > 0,
            "no source inventories for this selection; try news, imdb, cifar or digits"
        );
        ensure!(failed == 0, "{failed} of {attempted} inventories failed");
        Ok(())
    }
}

#[derive(Args)]
pub struct Benchmark {
    /// Workload ID, phase, or all native baselines
    selection: String,
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    #[arg(long, default_value = "out")]
    out_dir: PathBuf,
    /// Print the planned tasks without opening any upstream data
    #[arg(long)]
    dry_run: bool,
    /// Require matching split hashes, model scores, counts and diagnostics
    #[arg(long, conflicts_with = "dry_run")]
    check_snapshot: bool,
    /// Emit one aggregate result per workload
    #[arg(long)]
    json: bool,
}

impl Benchmark {
    pub fn run(&self) -> Result<()> {
        let cache = Cache::new(&self.data_dir)?;
        let tasks: Vec<_> = cache
            .catalog()
            .select(&self.selection)?
            .into_iter()
            .filter(|d| benchmark::supported(&d.info.id))
            .collect();
        ensure!(
            !tasks.is_empty(),
            "no native benchmarks in this selection; try atlas benchmark all --dry-run"
        );
        let mut failed = 0;
        for d in &tasks {
            let id = &d.info.id;
            let output = self.out_dir.join(id).join("benchmark.json");
            if self.dry_run {
                println!(
                    "{}",
                    json!({"id":id,"offline":true,"metric":d.info.metric,"split":d.download.split,"output":output})
                );
                continue;
            }
            match cache.benchmark(id) {
                Ok(scores) => {
                    write_record(&output, &scores)?;
                    if self.check_snapshot {
                        match scores.check_snapshot() {
                            Ok(delta) => {
                                eprintln!("PASS {id}: snapshot matched · max |Δ| {delta:.3e}")
                            }
                            Err(e) => {
                                failed += 1;
                                eprintln!("FAIL {id}: {e:#} · local result: {}", output.display());
                                continue;
                            }
                        }
                    }
                    if self.json {
                        println!("{}", serde_json::to_string(&scores)?);
                    } else if let benchmark::Report::Clustering(study) = scores {
                        println!(
                            "{id} · {} images · {} seeds × {} restarts · {}",
                            study.rows,
                            study.seeds,
                            study.restarts,
                            output.display()
                        );
                        for model in study.models {
                            println!(
                                "  {:12} mean ARI {:.8} · SD {:.8} · mean inertia {:.3}",
                                model.model, model.score, model.population_sd, model.mean_inertia
                            );
                        }
                        println!(
                            "  k-means++ minus random: {:+.8} mean ARI · higher on {} of {} seeds",
                            study.paired.mean_ari_difference,
                            study.paired.plus_plus_higher_ari,
                            study.seeds
                        );
                    } else if let benchmark::Report::Holdout(scores) = scores {
                        println!(
                            "{} · {} train / {} test · {}",
                            scores.id,
                            scores.train_rows,
                            scores.test_rows,
                            output.display()
                        );
                        for m in scores.models {
                            println!("  {:34} {} {:.8}", m.model, scores.metric, m.score);
                            if let benchmark::Details::Text { report, unfiltered } = &m.details {
                                let subset = &report.sensitivity;
                                let value = if scores.metric == "Macro-F1" {
                                    subset.macro_f1
                                } else {
                                    subset.accuracy
                                };
                                println!(
                                    "    {} (n={}): {:.8}",
                                    subset.selection, subset.rows, value
                                );
                                if let Some(raw) = unfiltered {
                                    println!(
                                        "    Unfiltered comparator (n={}): {:.8}",
                                        raw.report.full.rows, raw.report.full.macro_f1
                                    );
                                }
                            }
                        }
                    }
                }
                Err(e) => {
                    failed += 1;
                    eprintln!("FAIL {id}: {e:#}");
                }
            }
        }
        ensure!(
            failed == 0,
            "{failed} of {} native benchmarks failed",
            tasks.len()
        );
        Ok(())
    }
}

#[derive(Args)]
pub struct Tables {
    /// Dataset ID or phase. Workloads are processed one at a time.
    selection: String,
    #[arg(long, default_value = "data")]
    data_dir: PathBuf,
    /// Destination for aggregate profiles; also contains optional Python exports
    #[arg(long, default_value = "out")]
    out_dir: PathBuf,
    /// No writes; show the planned paths and split
    #[arg(long, conflicts_with = "check_reference")]
    dry_run: bool,
    /// Verify every projected value and its order against local Python exports
    #[arg(long)]
    check_reference: bool,
    /// Print one aggregate record per successful dataset
    #[arg(long)]
    json: bool,
}

impl Tables {
    pub fn run(&self, export: bool) -> Result<()> {
        let cache = Cache::new(&self.data_dir)?;
        let mut processed = 0;
        let mut failed = 0;
        for dataset in cache.catalog().select(&self.selection)? {
            let id = &dataset.info.id;
            if !prepare::supported(dataset) {
                eprintln!("SKIP {id:12} no native preparation · atlas inspect {id}");
                continue;
            }
            processed += 1;
            if let Err(err) = self.process(&cache, id, export) {
                eprintln!("FAIL {id:12} {err:#}");
                failed += 1;
            }
        }
        ensure!(processed > 0, "no native preparations in this selection");
        ensure!(failed == 0, "{failed} of {processed} preparations failed");
        Ok(())
    }

    fn process(&self, cache: &Cache, id: &str, export: bool) -> Result<()> {
        let dir = self.out_dir.join(id);
        // A subsequent profile-only run must not erase a checked comparison.
        let profile = dir.join(if self.check_reference {
            "parity.json"
        } else {
            "profile.json"
        });
        let destination = cache.prepared_path(id)?;
        if self.dry_run {
            let d = cache.catalog().get(id)?;
            let plan = json!({"id":id,"offline":true,"split":d.download.split,"profile":profile,"prepared":export.then_some(destination)});
            println!("{plan}");
            return Ok(());
        }
        let prepared = cache.prepare(id)?;
        let p = prepared.profile();
        let comparison = self
            .check_reference
            .then(|| prepared.compare_csv(&dir))
            .transpose()?;
        if export {
            prepared.save(&destination)?;
        }
        let mut record = serde_json::to_value(p)?;
        if let Some(parity) = &comparison {
            record["reference_check"] = serde_json::to_value(parity)?;
        }
        write_record(&profile, &record)?;
        if self.json {
            println!("{record}");
        } else {
            println!(
                "OK   {id:12} {} train / {} test · {} feature{} · {} repeated rows · {} test rows matching train · {}",
                p.train.target.rows,
                p.test.target.rows,
                p.features,
                if p.features == 1 { "" } else { "s" },
                p.repeated_rows,
                p.test_rows_matching_training,
                profile.display()
            );
            if export {
                println!("     splits: {}", destination.display());
            }
            if let Some(check) = comparison {
                println!(
                    "     parity: {} cells · max |Δ| {:.3e}",
                    check.cells, check.max_abs_difference
                );
            }
        }
        Ok(())
    }
}
