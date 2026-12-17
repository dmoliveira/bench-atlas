//! Browse the Bench Atlas research catalogue without a network connection.
//!
//! ```
//! use bench_atlas::Catalog;
//! let catalog = Catalog::load()?;
//! let dataset = catalog.get("bike")?;
//! assert_eq!(dataset.info.metric, "MAE ↓");
//! # Ok::<(), anyhow::Error>(())
//! ```

mod catalog;

pub use catalog::{Artifact, Catalog, Dataset, Description, Guide, ReferenceRun, Source};
