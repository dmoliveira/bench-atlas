//! Check a local export without installing Python. First: `make download ID=bike`.
use bench_atlas::Cache;

fn main() -> anyhow::Result<()> {
    let cache = Cache::new(std::env::args_os().nth(1).unwrap_or_else(|| "data".into()))?;
    let dataset = cache.prepare("bike")?;
    let (train, test) = dataset.indices();
    let mut reader = csv::Reader::from_reader(dataset.train_csv());
    let target = reader
        .headers()?
        .iter()
        .position(|s| s == "target")
        .unwrap();
    let mut total = 0.0;
    for row in reader.records() {
        total += row?[target].parse::<f64>()?;
    }
    println!(
        "{} training hours · {} held-out hours · train mean {:.2} rentals/hour",
        train.len(),
        test.len(),
        total / train.len() as f64
    );
    Ok(())
}
