//! Run with `cargo run --release --example download -- bike`.
use bench_atlas::Cache;

fn main() -> anyhow::Result<()> {
    let id = std::env::args().nth(1).unwrap_or_else(|| "cancer".into());
    let cache = Cache::new("data")?;
    let plan = cache.plan(&id)?;
    println!("{} bytes · {}", plan.bytes, plan.source.terms);
    for file in cache.download(&id)?.files {
        println!("{}  {}", file.sha256, file.path.display());
    }
    Ok(())
}
