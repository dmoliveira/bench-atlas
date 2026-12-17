//! Browse the Bench Atlas research catalogue without a network connection.
//!
//! ```
//! use bench_atlas::Catalog;
//! let catalog = Catalog::load()?;
//! let dataset = catalog.get("bike")?;
//! assert_eq!(dataset.info.metric, "MAE ↓");
//! # Ok::<(), anyhow::Error>(())
//! ```

mod access;
mod account;
mod archive;
pub mod benchmark;
mod catalog;
mod competition;
mod download;
pub mod inventory;
mod local;
pub mod prepare;
mod sample;
mod transfer;

pub use access::Access;
pub use catalog::{
    Artifact, Catalog, Dataset, Description, Guide, ReferenceRun, Research, Source, Verification,
};
pub use download::{Cache, DEFAULT_MAX_MIB, FileRecord, Plan, Receipt, State};
pub use sample::{Sample, SamplePlan};
