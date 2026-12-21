//! Offline, deterministic publication of the same records used by the SDK.
#[path = "site/digits.rs"]
mod digits;
#[path = "site/text.rs"]
mod text;
use anyhow::{Context, Result, ensure};
use base64::prelude::{BASE64_STANDARD, Engine as _};
use bench_atlas::{Catalog, Dataset, benchmark, inventory, prepare};
use minijinja::{Environment, UndefinedBehavior, context};
use pulldown_cmark::{Event, Options, Parser, html};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

const BASE: &str = "https://dmoliveira.github.io/bench-atlas/";
const REPO: &str = "https://github.com/dmoliveira/bench-atlas";
const VERSION: &str = env!("CARGO_PKG_VERSION");

// These are editorial groupings for readers, independent of the execution queue.
#[derive(Deserialize, Serialize)]
struct Island {
    slug: String,
    name: String,
    short: String,
    ids: Vec<String>,
}

fn check_map<'a>(
    islands: &'a [Island],
    catalog: &Catalog,
) -> Result<BTreeMap<&'a str, &'a Island>> {
    let mut by_id = BTreeMap::new();
    let mut symbols = BTreeSet::new();
    for asset in [
        "catalogue.js",
        "telescope.webp",
        "contours.svg",
        "hero.png",
        "hero.webp",
        "hero-600.webp",
        "hero-1080.webp",
        "islands-480.webp",
        "islands-804.webp",
        "islands-1080.webp",
        "fonts/fraunces-latin-wght-italic.woff2",
    ] {
        ensure!(
            fs::metadata(Path::new("docs").join(asset)).is_ok_and(|m| m.is_file() && m.len() > 0),
            "missing map asset: {asset}"
        );
    }
    let positions = [
        "science", "money", "places", "commerce", "language", "vision",
    ];
    ensure!(
        islands.iter().map(|i| i.slug.as_str()).eq(positions),
        "island order must match the illustrated map"
    );
    for island in islands {
        ensure!(!island.ids.is_empty(), "empty island: {}", island.slug);
        for id in &island.ids {
            catalog.get(id)?;
            ensure!(
                by_id.insert(id.as_str(), island).is_none(),
                "duplicate map entry: {id}"
            );
            for variant in ["symbol", "thumb"] {
                let symbol = fs::read(format!("docs/datasets/{id}/{variant}.webp"))
                    .with_context(|| format!("missing {variant} for {id}"))?;
                ensure!(
                    symbol.starts_with(b"RIFF")
                        && symbol.get(8..12) == Some(b"WEBP")
                        && symbols.insert(symbol),
                    "invalid or repeated {variant} for {id}"
                );
            }
        }
    }
    ensure!(
        by_id.len() == catalog.datasets().len(),
        "incomplete island map"
    );
    Ok(by_id)
}

struct Output {
    check: bool,
    count: usize,
}

impl Output {
    fn write(&mut self, path: impl AsRef<Path>, text: &str) -> Result<()> {
        let path = path.as_ref();
        let mut text = text
            .lines()
            .map(str::trim_end)
            .collect::<Vec<_>>()
            .join("\n");
        text.truncate(text.trim_end().len());
        text.push('\n');
        if !fs::read_to_string(path).is_ok_and(|existing| existing == text) {
            ensure!(!self.check, "{} is stale; run make site", path.display());
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, text)?;
        }
        self.count += 1;
        Ok(())
    }

    fn json(&mut self, path: impl AsRef<Path>, payload: &impl serde::Serialize) -> Result<()> {
        self.write(path, &serde_json::to_string_pretty(payload)?)
    }
}

fn markdown(body: &str) -> String {
    let parser = Parser::new_ext(body, Options::ENABLE_TABLES).map(|event| match event {
        Event::Html(text) | Event::InlineHtml(text) => Event::Text(text),
        other => other,
    });
    let mut html = String::new();
    html::push_html(&mut html, parser);
    // On narrow screens tables scroll independently of the report. Keep them
    // reachable by keyboard, including when the site is opened without JS.
    html.replace("<table>", "<table tabindex=\"0\">")
}

fn templates() -> Result<Environment<'static>> {
    let mut env = Environment::new();
    env.set_undefined_behavior(UndefinedBehavior::Strict);
    env.add_filter("score", |s: f64| format!("{s:.6}"));
    env.add_filter("decimal", |s: f64| format!("{s:.3}"));
    env.add_filter("percent", |s: f64| format!("{:.3}%", s * 100.));
    env.add_filter("first_line", |s: &str| {
        s.lines().next().unwrap_or_default().to_owned()
    });
    env.add_filter("integer", |n: u64| {
        let mut text = n.to_string();
        let mut pos = text.len();
        while pos > 3 {
            pos -= 3;
            text.insert(pos, ',');
        }
        text
    });
    env.add_filter(
        "total_bytes",
        |files: minijinja::value::ViaDeserialize<BTreeMap<String, bench_atlas::Artifact>>| {
            files.0.values().map(|f| f.bytes).sum::<u64>()
        },
    );
    env.add_filter("bytes", |bytes: u64| {
        if bytes >= 1_000_000_000 {
            format!("{:.2} GB", bytes as f64 / 1_000_000_000.)
        } else if bytes >= 1_000_000 {
            format!("{:.2} MB", bytes as f64 / 1_000_000.)
        } else {
            format!("{:.1} kB", bytes as f64 / 1_000.)
        }
    });
    env.add_filter("host", |url: &str| {
        url.split('/').nth(2).unwrap_or(url).to_string()
    });
    for (name, source) in [
        ("guide.md", include_str!("../templates/guide.md")),
        ("downloads.md", include_str!("../templates/downloads.md")),
        ("priorities.md", include_str!("../templates/priorities.md")),
        ("report.md", include_str!("../templates/report.md")),
        ("base.html", include_str!("../templates/base.html")),
        ("index.html", include_str!("../templates/index.html")),
        ("dataset.html", include_str!("../templates/dataset.html")),
        ("field-map.svg", include_str!("../templates/field-map.svg")),
        ("digits.svg", include_str!("../templates/digits.svg")),
    ] {
        env.add_template(name, source)?;
    }
    Ok(env)
}

// Keep the printable chart portable. It can be saved, printed and reopened
// as a single image without fetching fonts, icons or an external style sheet.
fn field_map(
    env: &Environment<'_>,
    islands: &[Island],
    reports: &BTreeMap<&str, &Dataset>,
    domains: usize,
) -> Result<String> {
    let embed = |path: &str| fs::read(path).map(|bytes| BASE64_STANDARD.encode(bytes));
    let mut symbols = BTreeMap::new();
    for &id in reports.keys() {
        symbols.insert(id, embed(&format!("docs/datasets/{id}/symbol.webp"))?);
    }
    Ok(env.get_template("field-map.svg")?.render(context! {
        islands, reports, symbols, domains, base => BASE,
        sea => embed("docs/islands.webp")?, compass => embed("docs/compass.webp")?,
        serif => embed("docs/fonts/fraunces-latin-wght-normal.woff2")?,
        sans => embed("docs/fonts/dm-sans-latin-wght-normal.woff2")?,
        serif_license => include_str!("../docs/fonts/fraunces-OFL.txt"),
        sans_license => include_str!("../docs/fonts/dm-sans-OFL.txt"),
    })?)
}

fn structured(data: &Value) -> Result<String> {
    Ok(serde_json::to_string(data)?.replace('<', "\\u003c"))
}

fn dataset_schema(dataset: &Dataset, url: &str) -> Value {
    let info = &dataset.info;
    let mut schema = json!({
        "@context": "https://schema.org",
        "@type": "Dataset",
        "name": info.name,
        "description": format!("{} {}", dataset.research.overview, info.protocol),
        "url": url, "image": format!("{url}symbol.webp"), "isBasedOn": info.source,
        "citation": dataset.research.url,
        "keywords": [&info.domain, &info.task, &info.name, "machine learning benchmark"],
        "creator": {"@type":"Organization", "name":dataset.research.steward},
        "includedInDataCatalog": { "@type":"DataCatalog", "name":"Bench Atlas", "url":BASE }
    });
    if let Some(source) = &dataset.native {
        schema["version"] = json!(source.revision);
        schema["distribution"] = Value::Array(source.files.iter().map(|(name, file)| {
            json!({"@type":"DataDownload","name":name, "contentUrl":file.url,"contentSize":format!("{} bytes",file.bytes)})
        }).collect());
    }
    schema
}

// Require the same number of held-out observations for each class before
// placing a published confusion matrix alongside the local run.
fn checked_confusion(matrix: &Value, profile: &Value) -> Result<benchmark::ConfusionSummary> {
    let counts: Vec<Vec<usize>> = serde_json::from_value(matrix.clone())?;
    let summary = benchmark::summarize_confusion(&counts)?;
    let test = &profile["test"]["target"];
    ensure!(
        test["rows"] == summary.rows
            && summary
                .classes
                .iter()
                .all(|c| test["counts"][c.label.to_string()] == c.support),
        "confusion matrix class supports do not match the held-out labels"
    );
    Ok(summary)
}

struct Evidence<'a> {
    mac: Option<&'a Value>,
    profile: Option<&'a Value>,
    scores: Option<&'a Value>,
    inventory: Option<&'a Value>,
}

fn publish_dataset(
    env: &Environment<'_>,
    out: &mut Output,
    d: &Dataset,
    evidence: Evidence<'_>,
    island: &Island,
    url: &str,
) -> Result<()> {
    let Evidence {
        mac,
        profile,
        scores,
        inventory,
    } = evidence;
    let id = &d.info.id;
    let dir = Path::new("docs/datasets").join(id);
    let guide = &d.download;
    let mut stats = json!({
        "id": id, "size": d.info.size, "structure": guide.shape, "statistics": guide.stat,
        "evidence": guide.evidence, "source":d.info.source, "split": guide.split,
        "metric": d.info.metric, "protocol": d.info.protocol, "distribution": guide.extra.get("dist"),
        "missing_cells":guide.missing, "repeated_rows":guide.duplicates,
        "native_archive_bytes": d.native.as_ref().map(|s|s.bytes()),
        "linux_reference": d.result, "macos_reproduction": mac,
    });
    if let Some(p) = profile {
        stats["rust_profile"] = p.clone();
    }
    if let Some(run) = scores {
        stats["rust_benchmark"] = run.clone();
        if matches!(id.as_str(), "news" | "imdb") {
            stats["text_crosscheck"] = json!("../../text-crosscheck.json");
        }
        if id == "digits" {
            stats["digits_crosscheck"] = json!("../../digits-crosscheck.json");
            let chart = env
                .get_template("digits.svg")?
                .render(context! {scores => run})?;
            out.write(dir.join("ari.svg"), &chart)?;
        }
    }
    if let Some(raw) = inventory {
        stats["source_inventory"] = raw.clone();
    }
    if let Some(paper) = guide.extra.get("published_matrix") {
        let summary = checked_confusion(&paper["confusion"], profile.context("missing profile")?)?;
        stats["literature"] =
            json!({"source": d.research.url, "reported": paper, "derived": summary});
    }
    out.json(dir.join("metadata.json"), d)?;
    out.json(dir.join("stats.json"), &stats)?;
    let body = env.get_template("report.md")?.render(
        context! { d, mac, profile, scores, inventory, literature => &stats["literature"], repo => REPO },
    )?;
    out.write(dir.join("README.md"), &format!(
        "<img align=\"right\" width=\"88\" alt=\"\" src=\"symbol.webp\">\n\n# {}\n\n[Interactive atlas]({url}) · [Metadata](metadata.json) · [Statistics](stats.json) · [All datasets](../../../DATASETS.md)\n\n{body}",
        d.info.name
    ))?;
    let terms = d.native.as_ref().map_or(&d.info.source, |s| &s.terms);
    let title = format!(
        "{} dataset: {} benchmark, splits and {} | Bench Atlas",
        d.info.name,
        d.info.task,
        d.info.metric.trim_end_matches(['↑', '↓']).trim()
    );
    let description = format!(
        "{} {}. {}",
        d.research.overview, guide.split, d.info.protocol
    );
    let page = env.get_template("dataset.html")?.render(context! {
        d, terms, title, description, url, scores, inventory, profile, island, body => markdown(&body),
        base => BASE, repo => REPO, root => "../../", version => VERSION,
        schema => structured(&dataset_schema(d, url))?,
    })?;
    out.write(dir.join("index.html"), &page)
}

// Publishing is entirely offline. A changed source pin, edition or reference
// must invalidate old evidence rather than attach it to the new preparation.
fn valid_hash(hash: &Value) -> bool {
    hash.as_str()
        .is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
}

// A dataset's SDK commands and the two rendered guides must agree with the
// pinned transfer size and the adapters available for that edition.
fn check_downloads(datasets: &[Dataset]) -> Result<()> {
    for d in datasets {
        let id = &d.info.id;
        let Some(source) = &d.native else {
            let expected = if d.download.competition.is_some() {
                format!("make check-access GROUP={id}\nmake download ID={id}\nmake verify ID={id}")
            } else {
                "make access GROUP=mslr\nmake download ID=mslr MAX_MIB=1536\nmake verify ID=mslr"
                    .to_owned()
            };
            ensure!(
                d.download.command == expected,
                "stale account acquisition instructions: {id}"
            );
            continue;
        };
        let mib = source.bytes().div_ceil(1 << 20);
        let mut command = format!("make download ID={id}");
        if mib > u64::from(bench_atlas::DEFAULT_MAX_MIB) {
            command.push_str(&format!(" MAX_MIB={mib}"));
        }
        let next = if prepare::supported(d) {
            "prepare"
        } else if inventory::supported(id) {
            "inventory"
        } else {
            "verify"
        };
        ensure!(
            d.download.command == format!("{command}\nmake {next} ID={id}")
                && matches!(
                    d.download.status.as_str(),
                    "verified download"
                        | "registry pin"
                        | "measured baseline"
                        | "measured Rust baselines"
                )
                && (d.download.status != "registry pin" || source.verification.is_some()),
            "stale native acquisition instructions: {id}"
        );
    }
    Ok(())
}

fn checked_content(
    value: &Value,
    total: usize,
    test: Option<usize>,
    has_unlabelled: bool,
) -> Result<inventory::ContentAudit> {
    let audit: inventory::ContentAudit = serde_json::from_value(value.clone())?;
    ensure!(
        (1..=total).contains(&audit.distinct_inputs)
            && audit.extra_copies == total - audit.distinct_inputs
            && audit.inputs_with_conflicting_labels
                <= audit.extra_copies.min(audit.distinct_inputs)
            && audit.overlap.is_some() == test.is_some(),
        "invalid source input totals"
    );
    if let (Some(n), Some(hits)) = (test, &audit.overlap) {
        let train = hits.test_records_matching_train;
        let other = hits.test_records_matching_unlabelled;
        let both = hits.test_records_matching_both;
        ensure!(
            hits.shared_train_test_inputs <= train
                && (hits.shared_train_test_inputs == 0) == (train == 0)
                && train <= n.min(audit.extra_copies)
                && other.is_some() == has_unlabelled
                && both.is_some() == has_unlabelled,
            "invalid training overlap"
        );
        if let (Some(other), Some(both)) = (other, both) {
            ensure!(
                both <= train.min(other) && other - both <= n.min(audit.extra_copies) - train,
                "invalid unlabelled overlap"
            );
        }
    }
    Ok(audit)
}

fn audited_inventories<'a>(
    catalog: &Catalog,
    snapshots: &'a [Value],
) -> Result<BTreeMap<&'a str, &'a Value>> {
    let mut by_id = BTreeMap::new();
    for snapshot in snapshots {
        let id = snapshot["id"].as_str().context("missing inventory ID")?;
        let d = catalog.get(id)?;
        let source = d.source()?;
        ensure!(
            inventory::supported(id) && by_id.insert(id, snapshot).is_none(),
            "unsupported or duplicate source inventory: {id}"
        );
        ensure!(
            source.files.len() == 1
                && source
                    .files
                    .values()
                    .all(|file| snapshot["archive_sha256"] == file.sha256)
                && snapshot["revision"] == source.revision,
            "inventory pin mismatch: {id}"
        );
        let parts = snapshot["partitions"]
            .as_object()
            .context("missing inventory partitions")?;
        let mut total = 0usize;
        let mut unique_total = 0usize;
        let mut largest = 0usize;
        for (name, p) in parts {
            let records: usize = serde_json::from_value(p["records"].clone())?;
            let unique: usize = serde_json::from_value(p["distinct_inputs"].clone())?;
            let counts: BTreeMap<String, usize> = serde_json::from_value(p["counts"].clone())?;
            ensure!(
                unique > 0
                    && unique <= records
                    && p["payload_bytes"].as_u64().is_some_and(|b| b > 0)
                    && if name == "unlabelled" {
                        counts.is_empty()
                    } else {
                        counts.values().sum::<usize>() == records
                    },
                "bad source counts: {id} {name}"
            );
            total += records;
            unique_total += unique;
            largest = largest.max(unique);
        }
        let test = parts
            .get("test")
            .map(|p| serde_json::from_value(p["records"].clone()))
            .transpose()?;
        let has_unlabelled = parts.contains_key("unlabelled");
        let audit = checked_content(&snapshot["content"], total, test, has_unlabelled)
            .with_context(|| format!("checking raw inputs for {id}"))?;
        let shared = audit
            .overlap
            .as_ref()
            .map_or(0, |v| v.shared_train_test_inputs);
        ensure!(
            (largest..=unique_total).contains(&audit.distinct_inputs)
                && shared <= unique_total - audit.distinct_inputs
                && (has_unlabelled || shared == unique_total - audit.distinct_inputs),
            "inconsistent partition overlap: {id}"
        );
        let cleaned = &snapshot["after_cleaning"];
        if let Some(reference) = d.download.extra.get("cleaning_reference") {
            let n = test.context("missing cleaning test split")?;
            let post = checked_content(&cleaned["content"], total, test, false)?;
            let matches = post
                .overlap
                .context("missing cleaned overlap")?
                .test_records_matching_train;
            let nonblank: usize =
                serde_json::from_value(cleaned["nonblank_test_records_matching_train"].clone())?;
            let blanks: usize = serde_json::from_value(cleaned["blank_test"].clone())?;
            ensure!(
                valid_hash(&cleaned["utf8_sha256"])
                    && cleaned["utf8_sha256"] == reference["utf8_sha256"]
                    && reference["documents"] == total
                    && cleaned["blank_train"]
                        .as_u64()
                        .is_some_and(|b| b <= (total - n) as u64)
                    && blanks <= n
                    && nonblank <= matches.min(n - blanks)
                    && matches - nonblank <= blanks,
                "cleaning parity or blank counts changed: {id}"
            );
        } else {
            ensure!(cleaned.is_null(), "missing cleaning reference for {id}");
        }
    }
    ensure!(
        catalog
            .datasets()
            .iter()
            .filter(|d| inventory::supported(&d.info.id))
            .all(|d| by_id.contains_key(d.info.id.as_str())),
        "missing source inventory"
    );
    Ok(by_id)
}

fn audited_profiles<'a>(
    catalog: &Catalog,
    profiles: &'a [Value],
    pairs: &[Value],
) -> Result<BTreeMap<&'a str, &'a Value>> {
    let mut by_id = BTreeMap::new();
    for p in profiles {
        let id = p["id"].as_str().context("missing profile ID")?;
        let d = catalog.get(id)?;
        let source = d.source()?;
        ensure!(
            prepare::supported(d) && by_id.insert(id, p).is_none(),
            "unsupported or duplicate profile: {id}"
        );
        let inputs = p["inputs"].as_array().context("missing profile inputs")?;
        ensure!(
            p["revision"] == source.revision
                && p["source"] == d.info.source
                && inputs.len() == source.files.len()
                && source.files.values().all(|file| inputs.iter().any(|v| {
                    v["sha256"] == file.sha256 && v["url"] == file.url && v["bytes"] == file.bytes
                })),
            "source mismatch: {id}"
        );
        let train = p["train"]["target"]["rows"]
            .as_u64()
            .context("missing training count")?;
        let test = p["test"]["target"]["rows"]
            .as_u64()
            .context("missing test count")?;
        ensure!(
            train > 0
                && test > 0
                && p["rows"] == train + test
                && p["shared_row_ids"] == 0
                && p["repeated_rows"].as_u64() == d.download.duplicates
                && p["missing_cells"].as_u64() == d.download.missing,
            "invalid partition summary: {id}"
        );
        for part in ["train", "test"] {
            ensure!(
                valid_hash(&p[part]["csv_sha256"]) && valid_hash(&p[part]["ids_sha256"]),
                "missing {part} fingerprint: {id}"
            );
            if !p["groups"].is_null() {
                ensure!(
                    p["groups"]["shared"] == 0 && valid_hash(&p[part]["groups_sha256"]),
                    "invalid {part} group audit: {id}"
                );
            }
        }
        if id == "har" {
            ensure!(
                p["groups"] == json!({"train":21,"test":9,"shared":0})
                    && (train, test) == (7352, 2947)
                    && p["features"] == 561,
                "stale HAR partition"
            );
            let dist = d
                .download
                .extra
                .get("dist")
                .context("missing HAR distribution")?
                .as_object()
                .context("missing class counts")?;
            ensure!(
                dist.len() == 6
                    && dist.iter().all(|(label, count)| {
                        let sum = p["train"]["target"]["counts"][label]
                            .as_u64()
                            .zip(p["test"]["target"]["counts"][label].as_u64())
                            .map(|(a, b)| a + b);
                        sum.is_some() && sum == count.as_u64()
                    }),
                "HAR class counts changed"
            );
        }
        let check = &p["reference_check"];
        let Some(r) = d.result.as_ref() else {
            ensure!(check.is_null(), "unpaired reference comparison: {id}");
            continue;
        };
        let pair = pairs
            .iter()
            .find(|pair| pair["reference"]["id"] == id)
            .context("missing reference fingerprints")?;
        ensure!(
            p["rows"] == r.train + r.test
                && p["features"] == r.features
                && p["train"]["target"]["rows"] == r.train
                && p["test"]["target"]["rows"] == r.test
                && p["missing_cells"] == r.missing
                && check["cells"] == (r.train + r.test) * (r.features + 1)
                && check["reference_csv_sha256"]["train"] == pair["train_csv_sha256"]
                && check["reference_csv_sha256"]["test"] == pair["test_csv_sha256"],
            "split or reference mismatch: {id}"
        );
    }
    ensure!(
        catalog
            .datasets()
            .iter()
            .filter(|d| prepare::supported(d))
            .all(|d| by_id.contains_key(d.info.id.as_str())),
        "missing native profile"
    );
    Ok(by_id)
}

fn audited_benchmarks<'a>(
    catalog: &Catalog,
    profiles: &BTreeMap<&str, &Value>,
    inventories: &BTreeMap<&str, &Value>,
    runs: &'a [Value],
) -> Result<BTreeMap<&'a str, &'a Value>> {
    let mut by_id = BTreeMap::new();
    for run in runs {
        let id = run["id"].as_str().context("missing benchmark ID")?;
        let d = catalog.get(id)?;
        ensure!(
            benchmark::supported(id) && by_id.insert(id, run).is_none(),
            "unsupported or duplicate benchmark: {id}"
        );
        ensure!(
            run["engine"] == "bench-atlas/rust"
                && run["revision"] == d.source()?.revision
                && run["metric"] == d.info.metric.trim_end_matches(['↑', '↓']).trim(),
            "benchmark edition or metric changed: {id}"
        );
        if id == "digits" {
            digits::audit(
                run,
                inventories.get(id).context("missing Digits inventory")?,
            )?;
            continue;
        }
        let profile = profiles.get(id).context("benchmark without profile")?;
        for part in ["train", "test"] {
            ensure!(
                run[format!("{part}_rows")] == profile[part]["target"]["rows"]
                    && ["csv_sha256", "ids_sha256", "groups_sha256"]
                        .iter()
                        .all(|key| run[format!("{part}_{key}")] == profile[part][key]),
                "benchmark does not match {id} {part} partition"
            );
        }
        let models = run["models"]
            .as_array()
            .context("missing model measurements")?;
        let mut names = BTreeSet::new();
        ensure!(!models.is_empty(), "missing baselines for {id}");
        for m in models {
            let name = m["model"].as_str().context("missing model name")?;
            ensure!(
                !name.is_empty() && names.insert(name) && m["score"].is_f64(),
                "duplicate model or missing score: {id} {name}"
            );
            if id == "har" {
                let summary = checked_confusion(&m["confusion"], profile)?;
                ensure!(
                    summary.classes.len() == 6
                        && m["score"] == summary.macro_f1
                        && m["accuracy"] == summary.accuracy
                        && m["participant_macro_f1"]["count"] == profile["groups"]["test"]
                        && m["classes"] == serde_json::to_value(&summary.classes)?,
                    "scores do not match the HAR confusion matrix for {name}"
                );
            }
        }
    }
    ensure!(
        catalog
            .datasets()
            .iter()
            .filter(|d| benchmark::supported(&d.info.id))
            .all(|d| by_id.contains_key(d.info.id.as_str())),
        "missing Rust benchmark snapshot"
    );
    Ok(by_id)
}

fn main() -> Result<()> {
    let mut out = Output {
        check: std::env::args().any(|arg| arg == "--check"),
        count: 0,
    };
    let env = templates()?;
    let catalog = Catalog::load()?;
    let datasets = catalog.datasets();
    let islands: Vec<Island> =
        serde_json::from_str(include_str!("../assets/bench-atlas/islands.json"))?;
    let island_for = check_map(&islands, &catalog)?;
    let reports: BTreeMap<_, _> = datasets.iter().map(|d| (d.info.id.as_str(), d)).collect();
    check_downloads(datasets)?;
    let ids: BTreeSet<_> = datasets.iter().map(|d| d.info.id.as_str()).collect();
    let synthetic = csv::ReaderBuilder::new()
        .delimiter(b'|')
        .from_path("synthetic.psv")?
        .deserialize::<BTreeMap<String, String>>()
        .collect::<Result<Vec<_>, _>>()?;
    ensure!(synthetic.len() == 15, "unexpected synthetic study count");
    let pairs: Vec<Value> =
        serde_json::from_str(include_str!("../docs/reproduction-macos-arm64.json"))?;
    let mut snapshots: Vec<Value> = serde_json::from_str(include_str!("../docs/p1-profiles.json"))?;
    ensure!(
        snapshots.len() == 9 && snapshots.iter().all(|p| !p["reference_check"].is_null()),
        "incomplete P1 audit"
    );
    snapshots.extend(serde_json::from_str::<Vec<Value>>(include_str!(
        "../docs/extended-profiles.json"
    ))?);
    snapshots.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    let profiles = audited_profiles(&catalog, &snapshots, &pairs)?;
    let results: Vec<Value> = serde_json::from_str(include_str!("../docs/rust-results.json"))?;
    let raw: Vec<Value> = serde_json::from_str(include_str!("../docs/source-inventories.json"))?;
    let inventories = audited_inventories(&catalog, &raw)?;
    let scores = audited_benchmarks(&catalog, &profiles, &inventories, &results)?;
    text::audit(&profiles, &inventories, &scores)?;
    out.json("docs/profiles.json", &snapshots)?;
    let mut observed = BTreeMap::new();
    for pair in &pairs {
        let id = pair["observed"]["id"]
            .as_str()
            .context("missing replication ID")?;
        ensure!(
            serde_json::to_value(&catalog.get(id)?.result)? == pair["reference"],
            "stale reference for {id}"
        );
        ensure!(
            observed.insert(id, &pair["observed"]).is_none(),
            "duplicate replication for {id}"
        );
    }
    let native = datasets.iter().filter(|d| d.native.is_some()).count();
    let verified = datasets
        .iter()
        .filter(|d| d.native.is_some() && d.download.status != "registry pin")
        .count();
    let competitions = catalog.select("kaggle")?.len();
    let samples = datasets
        .iter()
        .filter(|d| d.native.as_ref().is_some_and(|s| s.sample.is_some()))
        .count();
    let runs = datasets.iter().filter(|d| d.result.is_some()).count();
    let domains: BTreeSet<_> = datasets.iter().map(|d| &d.info.domain).collect();
    let tasks: BTreeSet<_> = datasets.iter().map(|d| &d.info.task).collect();
    out.write(
        "docs/field-map.svg",
        &field_map(&env, &islands, &reports, domains.len())?,
    )?;
    out.json(
        "docs/manifest.json",
        &json!({"version":VERSION,"datasets": datasets, "synthetic": synthetic,
            "source_inventory":{"results":"source-inventories.json","datasets":inventories.keys().collect::<Vec<_>>()},
            "text_crosscheck":{"results":"text-crosscheck.json","datasets":["imdb","news"]},
            "digits_crosscheck":{"results":"digits-crosscheck.json","datasets":["digits"]},
            "rust_preparation": {"profiles":"profiles.json","datasets":profiles.keys().collect::<Vec<_>>()},
            "rust_benchmarks": {"results":"rust-results.json","datasets":scores.keys().collect::<Vec<_>>()}}),
    )?;
    for (template, path) in [
        ("guide.md", "DATASETS.md"),
        ("downloads.md", "DOWNLOADS.md"),
        ("priorities.md", "PRIORITIES.md"),
    ] {
        let text = env
            .get_template(template)?
            .render(context! {datasets, native, verified, competitions, runs, synthetic, profiles, scores, inventories, base => BASE})?;
        out.write(path, &text)?;
    }
    let mut sitemap = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n  <url><loc>{BASE}</loc></url>\n"
    );
    let mut entries = Vec::new();
    for d in datasets {
        let id = d.info.id.as_str();
        let url = format!("{BASE}datasets/{id}/");
        entries.push(json!({"@type":"Dataset", "name": d.info.name, "description":d.research.overview, "url":url}));
        sitemap.push_str(&format!("  <url><loc>{url}</loc></url>\n"));
        publish_dataset(
            &env,
            &mut out,
            d,
            Evidence {
                mac: observed.get(id).copied(),
                profile: profiles.get(id).copied(),
                scores: scores.get(id).copied(),
                inventory: inventories.get(id).copied(),
            },
            island_for[id],
            &url,
        )
        .with_context(|| format!("publishing {id}"))?;
    }
    sitemap.push_str(&format!("  <url><loc>{BASE}paper/</loc></url>\n</urlset>"));
    out.write("docs/sitemap.xml", &sitemap)?;
    for entry in fs::read_dir("docs/datasets")? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            ensure!(
                ids.contains(entry.file_name().to_string_lossy().as_ref()),
                "orphaned dataset directory: {:?}",
                entry.path()
            );
        }
    }
    let description = format!(
        "Explore {} machine learning datasets across {} domains. Find source files, Rust downloads, train/test splits, metrics, papers and reproducible baseline scores.",
        datasets.len(),
        domains.len()
    );
    let schema = json!({"@context":"https://schema.org","@type":"DataCatalog","name":"Bench Atlas","url":BASE,"description":description,"dataset":entries});
    let page = env.get_template("index.html")?.render(context! {
        title => "Bench Atlas · Machine learning datasets and reproducible benchmarks",
        description, url => BASE, base => BASE, root => "", repo => REPO, version => VERSION,
        datasets, reports, islands, tasks, domains, runs, native, verified, competitions, samples, profiles, scores, inventories, schema => structured(&schema)?,
    })?;
    out.write("docs/index.html", &page)?;
    println!(
        "{} files · {} dataset reports · {native} native sources · {} inventories · {} preparations · {} Rust suites · {runs} Python runs",
        out.count,
        datasets.len(),
        inventories.len(),
        profiles.len(),
        scores.len()
    );
    Ok(())
}
