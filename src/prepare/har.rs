//! UCI HAR v1.0: the published feature vectors, not the raw signal channels.
use super::archive::{archive, member};
use super::split::Split;
use super::table::{Kind, Table};
use crate::Receipt;
use anyhow::{Context, Result, ensure};
use csv::StringRecord;
use std::collections::HashSet;
use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Read, Seek};
use zip::ZipArchive;

const FEATURES: usize = 561;
const TRAIN: usize = 7352;
const TEST: usize = 2947;
const LABELS: [&str; 6] = [
    "WALKING",
    "WALKING_UPSTAIRS",
    "WALKING_DOWNSTAIRS",
    "SITTING",
    "STANDING",
    "LAYING",
];

fn text<R: Read + Seek>(zip: &mut ZipArchive<R>, name: &str) -> Result<String> {
    let mut s = String::new();
    member(zip, &format!("UCI HAR Dataset/{name}.txt"), 128 * 1024)?.read_to_string(&mut s)?;
    Ok(s)
}

fn dictionary(input: &str, count: usize) -> Result<Vec<&str>> {
    let mut names = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let mut pair = line.split_whitespace();
        let ordinal = pair
            .next()
            .context("missing field index")?
            .parse::<usize>()?;
        let name = pair.next().context("missing field label")?;
        ensure!(
            ordinal == index + 1 && pair.next().is_none(),
            "invalid HAR dictionary"
        );
        names.push(name);
    }
    ensure!(names.len() == count, "wrong HAR dictionary size");
    Ok(names)
}

fn group_ids(text: &str, rows: usize, subjects: usize) -> Result<Vec<u32>> {
    let groups: Vec<u32> = text
        .lines()
        .map(|s| s.trim().parse())
        .collect::<Result<_, _>>()?;
    ensure!(
        groups.len() == rows
            && groups.iter().all(|g| (1..=30).contains(g))
            && groups.iter().collect::<HashSet<_>>().len() == subjects,
        "unexpected participant count or missing participant ID"
    );
    Ok(groups)
}

fn append(table: &mut Table, x: impl Read, labels: &str, expected: usize) -> Result<()> {
    let start = table.len();
    let mut labels = labels.lines();
    for line in BufReader::new(x).lines() {
        let line = line?;
        let label = labels.next().context("missing activity label")?.trim();
        ensure!(
            (1..=6).contains(&label.parse::<u8>()?),
            "invalid activity label"
        );
        let record: StringRecord = line.split_ascii_whitespace().chain([label]).collect();
        table.push(&record)?;
    }
    ensure!(
        table.len() == start + expected && labels.next().is_none(),
        "misaligned HAR feature and label rows"
    );
    Ok(())
}

pub(super) fn load(receipt: &Receipt) -> Result<(Table, Split)> {
    let mut outer = archive(File::open(&receipt.files[0].path)?)?;
    let mut inner = Vec::with_capacity(61_000_000);
    member(&mut outer, "UCI HAR Dataset.zip", 61_000_000)?.read_to_end(&mut inner)?;
    let mut zip = archive(Cursor::new(inner))?;
    ensure!(
        dictionary(&text(&mut zip, "activity_labels")?, LABELS.len())? == LABELS,
        "changed HAR label mapping"
    );
    let features = text(&mut zip, "features")?;
    // Some frequency-domain names repeat across axes. The supplied ordinal
    // disambiguates them without dropping columns or inventing axis labels.
    let names = dictionary(&features, FEATURES)?
        .into_iter()
        .enumerate()
        .map(|(j, name)| format!("f{:03}_{name}", j + 1))
        .chain(["target".to_string()]);
    let mut t = Table::with_capacity(names, Kind::Float, true, "activity (1–6)", 86 * 1024 * 1024)?;
    t.fields[FEATURES].kind = Kind::Integer;
    let mut groups = Vec::with_capacity(TRAIN + TEST);
    for (part, n, subjects) in [("train", TRAIN, 21), ("test", TEST, 9)] {
        let ids = text(&mut zip, &format!("{part}/subject_{part}"))?;
        groups.extend(group_ids(&ids, n, subjects)?);
        let labels = text(&mut zip, &format!("{part}/y_{part}"))?;
        let input = member(
            &mut zip,
            &format!("UCI HAR Dataset/{part}/X_{part}.txt"),
            64 * 1024 * 1024,
        )?;
        append(&mut t, input, &labels, n)?;
    }
    t.groups = Some(groups);
    let split = Split::official(
        t.len(),
        TRAIN,
        "official participant split (train followed by test)",
    )?;
    Ok((t, split))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_dictionary_or_window_misalignment() -> Result<()> {
        assert!(dictionary("1 a\n1 b", 2).is_err());
        assert_eq!(dictionary("1 a\n2 a", 2)?, ["a", "a"]);
        assert!(group_ids("1\n31", 2, 2).is_err());
        let mut table = Table::new(["x", "y", "target"], Kind::Float, true, "activity")?;
        for (x, y) in [
            ("1 2\n", ""),
            ("1\n", "4"),
            ("1 2\n", "7"),
            ("1 2\n", "3\n5"),
        ] {
            assert!(append(&mut table, x.as_bytes(), y, 1).is_err());
        }
        Ok(())
    }
}
