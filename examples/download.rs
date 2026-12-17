//! Run with `cargo run --release --example download -- bike`.
use bench_atlas::Cache;

fn main() -> anyhow::Result<()> {
    let id = std::env::args().nth(1).unwrap_or_else(|| "cancer".into());
    let cache = Cache::new(std::env::args_os().nth(2).unwrap_or_else(|| "data".into()))?;
    let plan = cache.access(&id, false)?;
    println!("{} · {} · {}", plan.method, plan.status, plan.terms);
    if let Some(bytes) = plan.bytes {
        println!("{bytes} bytes");
    }
    for file in cache.download(&id)?.files {
        println!("{}  {}", file.sha256, file.path.display());
    }
    Ok(())
}
