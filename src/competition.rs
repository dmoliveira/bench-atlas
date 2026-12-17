//! Check provider archives before trusting the first local digest. A ZIP name
//! alone cannot distinguish several competitions with train.csv and test.csv.
use crate::{
    Cache,
    archive::archive,
    download::{MIB, RESERVE},
};
use anyhow::{Context, Result, bail, ensure};
use std::collections::HashSet;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, Read, Seek, Write};
use std::path::{Path, PathBuf};

type Member = (&'static str, &'static [&'static str]);

// Inspect distinguishing fields rather than imposing a column order on the
// provider. WEB10K is already authenticated against Microsoft's published MD5.
fn layout(id: &str) -> Result<&'static [Member]> {
    Ok(match id {
        "ames" => &[("train.csv", &[]), ("test.csv", &[])],
        "credit" => &[
            (
                "application_train.csv",
                &["SK_ID_CURR", "TARGET", "NAME_CONTRACT_TYPE"],
            ),
            (
                "application_test.csv",
                &["SK_ID_CURR", "NAME_CONTRACT_TYPE"],
            ),
            (
                "bureau.csv",
                &["SK_ID_CURR", "SK_ID_BUREAU", "CREDIT_ACTIVE"],
            ),
        ],
        "rossmann" => &[
            (
                "train.csv",
                &["Store", "Date", "Sales", "Customers", "Promo"],
            ),
            ("test.csv", &["Id", "Store", "Date", "Promo"]),
            ("store.csv", &["Store", "StoreType", "Assortment"]),
        ],
        "mslr" => &[("train.txt", &[]), ("vali.txt", &[]), ("test.txt", &[])],
        "ieee" => &[
            (
                "train_transaction.csv",
                &["TransactionID", "isFraud", "TransactionAmt"],
            ),
            ("test_transaction.csv", &["TransactionID", "TransactionAmt"]),
            ("train_identity.csv", &["TransactionID", "DeviceType"]),
            ("test_identity.csv", &["TransactionID", "DeviceType"]),
        ],
        "santander" => &[
            ("train.csv", &["ID_code", "target", "var_0", "var_199"]),
            ("test.csv", &["ID_code", "var_0", "var_199"]),
        ],
        "porto" => &[
            ("train.csv", &["id", "target", "ps_ind_01", "ps_car_01_cat"]),
            ("test.csv", &["id", "ps_ind_01", "ps_car_01_cat"]),
        ],
        "m5" => &[
            ("calendar.csv", &["date", "wm_yr_wk", "d"]),
            ("sell_prices.csv", &["store_id", "item_id", "sell_price"]),
            (
                "sales_train_validation.csv",
                &["id", "item_id", "store_id", "d_1913"],
            ),
            (
                "sales_train_evaluation.csv",
                &["id", "item_id", "store_id", "d_1941"],
            ),
        ],
        "otto" => &[("train.jsonl", &[]), ("test.jsonl", &[])],
        _ => bail!("unsupported archive layout: {id}"),
    })
}

#[derive(Default)]
struct Inspection {
    found: HashSet<&'static str>,
    expanded: u64,
    train: Vec<u8>,
    blind: Vec<u8>,
}

impl Inspection {
    fn scan(&mut self, file: File, dir: &Path, id: &str, nested: bool) -> Result<()> {
        let required = layout(id)?;
        let mut zip = archive(file).context("invalid provider archive")?;
        for index in 0..zip.len() {
            let entry = zip.by_index(index)?;
            if entry.is_dir() {
                continue;
            }
            let base = entry
                .name()?
                .rsplit('/')
                .next()
                .unwrap()
                .to_ascii_lowercase();
            let size = entry.size();
            self.expanded = self
                .expanded
                .checked_add(size)
                .context("ZIP size overflow")?;
            ensure!(
                self.expanded <= 64 * 1024 * MIB,
                "unexpectedly large expanded archive"
            );
            let mut reader = BufReader::new(entry.take(size + 1));
            if let Some(&(name, columns)) = required.iter().find(|(n, _)| *n == base) {
                ensure!(size > 0, "empty {name} in the {id} archive");
                ensure!(
                    self.found.insert(name) || id == "mslr",
                    "duplicate {name} in the {id} archive"
                );
                match id {
                    "ames" => {
                        ensure!(size <= 2 * MIB, "unexpectedly large House Prices CSV");
                        let dest = if name == "train.csv" {
                            &mut self.train
                        } else {
                            &mut self.blind
                        };
                        reader.read_to_end(dest)?;
                    }
                    "mslr" => {}
                    _ => check_header(&mut reader, id, name, columns)?,
                }
            } else if !nested
                && let Some(stem) = base.strip_suffix(".zip")
                && required
                    .iter()
                    .any(|(name, _)| *name == stem || name.split('.').next() == Some(stem))
            {
                // Older competitions wrap individual CSVs in train.zip or
                // train.csv.zip. Inspect the actual member, not just its wrapper.
                ensure!(
                    fs2::available_space(dir)?.saturating_sub(RESERVE) >= size,
                    "not enough temporary space to check nested ZIP ({size} bytes)"
                );
                let mut inner = tempfile::tempfile_in(dir)?;
                io::copy(&mut reader, &mut inner)?;
                inner.rewind()?;
                self.scan(inner, dir, id, true)?;
            }
            // A read to EOF also verifies the CRC of every unselected member.
            io::copy(&mut reader, &mut io::sink())?;
            ensure!(
                reader.get_ref().limit() == 1,
                "unexpected decompressed size"
            );
        }
        Ok(())
    }
}

fn check_header(reader: &mut impl BufRead, id: &str, name: &str, columns: &[&str]) -> Result<()> {
    let mut first = Vec::new();
    reader.take(MIB).read_until(b'\n', &mut first)?;
    ensure!(
        first.len() < MIB as usize,
        "oversized first record in {name}"
    );
    if id == "otto" {
        let row: serde_json::Value =
            serde_json::from_slice(&first).context("invalid OTTO JSONL")?;
        ensure!(
            row["session"].is_u64() && row["events"].is_array(),
            "unexpected OTTO session in {name}"
        );
    } else {
        let mut csv = csv::Reader::from_reader(first.as_slice());
        let header = csv.headers()?;
        ensure!(
            columns.iter().all(|col| header.iter().any(|h| h == *col)),
            "unexpected {name} columns for {id}; check the competition archive"
        );
        if name.contains("test") {
            ensure!(
                !header
                    .iter()
                    .any(|h| matches!(h, "target" | "TARGET" | "isFraud" | "Sales" | "Customers")),
                "unexpected training column in {name}"
            );
        }
    }
    Ok(())
}

/// The blind CSV is used only to check feature alignment and disjoint IDs.
/// The optional return value is the unchanged labelled House Prices file.
pub(crate) fn validate(path: &Path, id: &str) -> Result<Option<Vec<u8>>> {
    let mut check = Inspection::default();
    check.scan(
        File::open(path)?,
        path.parent().context("missing archive directory")?,
        id,
        false,
    )?;
    for &(name, _) in layout(id)? {
        ensure!(
            check.found.contains(name),
            "missing {name} in the {id} archive"
        );
    }
    if id != "ames" {
        return Ok(None);
    }
    check_ames(&check.train, &check.blind)?;
    Ok(Some(check.train))
}

fn check_ames(train: &[u8], blind: &[u8]) -> Result<()> {
    let mut train = csv::Reader::from_reader(train);
    let mut blind = csv::Reader::from_reader(blind);
    let labels = train.headers()?;
    let features = blind.headers()?;
    ensure!(
        labels.len() == 81
            && labels.get(80) == Some("SalePrice")
            && labels.iter().take(80).eq(features.iter())
            && features.get(0) == Some("Id")
            && features.iter().collect::<HashSet<_>>().len() == 80
            && ["MSSubClass", "Neighborhood", "GrLivArea", "SaleCondition"]
                .iter()
                .all(|name| features.iter().any(|h| h == *name))
            && !features.iter().any(|h| h.is_empty() || h == "SalePrice"),
        "expected 79 matching House Prices predictors, Id and a train-only SalePrice"
    );
    let mut ids = HashSet::new();
    for (mut csv, expected, labelled) in [(train, 1460, true), (blind, 1459, false)] {
        let mut count = 0;
        for row in csv.records() {
            let row = row?;
            let id = row[0].parse::<u32>().context("invalid House Prices Id")?;
            ensure!(
                id > 0 && ids.insert(id),
                "duplicate or overlapping House Prices Id"
            );
            if labelled {
                let price = row[80].parse::<f64>().context("invalid SalePrice")?;
                ensure!(
                    price.is_finite() && price > 0.,
                    "SalePrice must be positive and finite"
                );
            }
            count += 1;
        }
        ensure!(
            count == expected,
            "expected {expected} House Prices rows, found {count}"
        );
    }
    Ok(())
}

impl Cache {
    /// Export only the original labelled table for the handover's Python
    /// loader. Never replace a different local file or extract arbitrary paths.
    pub fn export_ames_train(&self) -> Result<PathBuf> {
        let receipt = self.verify("ames")?;
        let data = validate(&receipt.files[0].path, "ames")?.context("missing labelled CSV")?;
        let dir = self.root.join("ames");
        let path = dir.join("train.csv");
        fs::create_dir_all(&dir)?;
        if path.try_exists()? {
            let meta = path.symlink_metadata()?;
            ensure!(
                meta.is_file() && meta.len() == data.len() as u64 && fs::read(&path)? == data,
                "existing {} differs from the original; move it aside first",
                path.display()
            );
        } else {
            let mut temp = tempfile::NamedTempFile::new_in(dir)?;
            temp.write_all(&data)?;
            temp.as_file().sync_all()?;
            temp.persist_noclobber(&path)?;
        }
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;
    use zip::{ZipWriter, write::SimpleFileOptions};

    fn bundle(files: &[(&str, &[u8])]) -> Result<Vec<u8>> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        for &(name, data) in files {
            zip.start_file(name, SimpleFileOptions::default())?;
            zip.write_all(data)?;
        }
        Ok(zip.finish()?.into_inner())
    }

    #[test]
    fn checks_contents_of_nested_archives_not_just_shared_filenames() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let path = tmp.path().join("competition.zip");
        let train = b"ID_code,target,var_0,var_199\nsample,0,1,2\n";
        let test = b"ID_code,var_0,var_199\nblind,1,3\n";
        for (name, valid) in [
            ("train.csv", true),
            ("wrong.csv", false),
            ("../train.csv", false),
        ] {
            let inner = bundle(&[(name, train)])?;
            fs::write(
                &path,
                bundle(&[("train.csv.zip", &inner), ("test.csv", test)])?,
            )?;
            assert_eq!(validate(&path, "santander").is_ok(), valid);
            assert!(validate(&path, "porto").is_err());
            assert!(validate(&path, "ames").is_err());
        }
        let leaked = b"ID_code,var_0,var_199,target\nblind,1,3,0\n";
        fs::write(
            &path,
            bundle(&[("train.csv", train), ("test.csv", leaked)])?,
        )?;
        assert!(validate(&path, "santander").is_err());
        Ok(())
    }

    fn houses(start: usize, count: usize, price: Option<&str>) -> Vec<u8> {
        let mut header = "Id,MSSubClass,Neighborhood,GrLivArea,SaleCondition".to_string();
        for i in 0..75 {
            header.push_str(&format!(",f{i}"));
        }
        if price.is_some() {
            header.push_str(",SalePrice");
        }
        let mut content = format!("{header}\r\n");
        let fields = ",1".repeat(79);
        let target = price.map_or_else(String::new, |p| format!(",{p}"));
        for id in start..start + count {
            content.push_str(&format!("{id}{fields}{target}\r\n"));
        }
        content.into_bytes()
    }

    #[test]
    fn ames_rejects_leakage_and_exports_only_unmodified_training_rows() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let cache = Cache::new(tmp.path())?;
        let dir = tmp.path().join("ames");
        fs::create_dir(&dir)?;
        let original = dir.join("house-prices-advanced-regression-techniques.zip");
        let train = houses(1, 1460, Some("42000"));
        let blind = houses(1461, 1459, None);
        assert!(check_ames(&train, &houses(1460, 1459, None)).is_err());
        assert!(check_ames(&train, &houses(1461, 1458, None)).is_err());
        assert!(check_ames(&train, &houses(1461, 1459, Some("42000"))).is_err());
        for value in ["0", "NaN"] {
            let bad = houses(1, 1460, Some(value));
            fs::write(
                &original,
                bundle(&[("train.csv", &bad), ("test.csv", &blind)])?,
            )?;
            assert!(cache.download("ames").is_err());
            assert!(!cache.raw_directory("ames")?.exists());
        }
        fs::write(
            &original,
            bundle(&[("train.csv", &train), ("test.csv", &blind)])?,
        )?;
        cache.download("ames")?;
        fs::remove_file(original)?;
        assert!(!dir.join("train.csv").exists());
        let file = cache.export_ames_train()?;
        assert_eq!(cache.export_ames_train()?, file);
        assert_eq!(fs::read(&file)?, train);
        assert!(!dir.join("test.csv").exists());
        fs::write(&file, b"personal copy")?;
        assert!(cache.export_ames_train().is_err());
        assert_eq!(fs::read(file)?, b"personal copy");
        Ok(())
    }
}
