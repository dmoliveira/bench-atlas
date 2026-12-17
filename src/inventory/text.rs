use super::{Scan, archive, digest};
use anyhow::{Context, Result, ensure};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};

pub(super) fn news(input: impl Read, inventory: &mut Scan) -> Result<()> {
    let mut longest = 0;
    archive::files(input, |name, bytes, file| {
        let mut fields = name.split('/');
        let part = match fields.next() {
            Some("20news-bydate-train") => "train",
            Some("20news-bydate-test") => "test",
            _ => anyhow::bail!("unexpected newsgroup edition"),
        };
        let topic = fields.next().context("missing topic")?;
        let number = fields.next().context("missing message number")?;
        ensure!(
            number.parse::<u32>().is_ok() && fields.next().is_none() && bytes > 0,
            "invalid newsgroup document"
        );
        inventory.add(part, Some(topic), bytes, digest(file, bytes)?);
        longest = longest.max(bytes);
        Ok(())
    })?;
    inventory.check("train", 11314, 20)?;
    inventory.check("test", 7532, 20)?;
    ensure!(
        inventory.partitions["train"]
            .counts
            .keys()
            .eq(inventory.partitions["test"].counts.keys()),
        "topics differ between newsgroup partitions"
    );
    inventory
        .measurements
        .insert("largest_document_bytes", longest);
    Ok(())
}

fn film_ids(input: impl Read, films: &mut HashMap<u32, u64>) -> Result<()> {
    let mut n = 0;
    for line in BufReader::new(input).lines() {
        let line = line?;
        let (_, suffix) = line
            .split_once("/title/tt")
            .context("missing film reference")?;
        let id = suffix
            .split('/')
            .next()
            .context("missing film ID")?
            .parse()?;
        *films.entry(id).or_default() += 1;
        n += 1;
    }
    ensure!(n == 12_500, "unexpected labelled URL count");
    Ok(())
}

// These fields validate the release layout, not the learning features.
fn review_id(filename: &str, folder: &str) -> Result<u32> {
    let (number, rating) = filename
        .strip_suffix(".txt")
        .and_then(|s| s.split_once('_'))
        .context("invalid review filename")?;
    let id = number.parse()?;
    let rating = rating.parse::<u8>()?;
    ensure!(
        matches!(
            (folder, rating),
            ("pos", 7..=10) | ("neg", 1..=4) | ("unsup", 0)
        ),
        "unexpected rating for review directory"
    );
    ensure!(
        id < if folder == "unsup" { 50_000 } else { 12_500 },
        "review ID outside partition"
    );
    Ok(id)
}

pub(super) fn imdb(input: impl Read, inventory: &mut Scan) -> Result<()> {
    let mut films = [HashMap::new(), HashMap::new()];
    let mut seen = HashSet::new();
    let mut url_files = 0;
    archive::files(input, |name, bytes, file| {
        let mut fields = name
            .strip_prefix("aclImdb/")
            .context("unexpected IMDb edition")?
            .split('/');
        let (part, index) = match fields.next() {
            Some("train") => ("train", 0),
            Some("test") => ("test", 1),
            Some("README" | "imdb.vocab" | "imdbEr.txt") => return Ok(()),
            _ => anyhow::bail!("unexpected IMDb directory"),
        };
        let folder = fields.next().context("missing IMDb member")?;
        let (partition, label) = match folder {
            "neg" => (part, Some("negative")),
            "pos" => (part, Some("positive")),
            "unsup" if part == "train" => ("unlabelled", None),
            "urls_neg.txt" | "urls_pos.txt" => {
                ensure!(
                    bytes < 2_000_000 && fields.next().is_none(),
                    "invalid IMDb reference list"
                );
                url_files += 1;
                return film_ids(file, &mut films[index]);
            }
            "labeledBow.feat" | "unsupBow.feat" | "urls_unsup.txt" => return Ok(()),
            _ => anyhow::bail!("unknown IMDb member"),
        };
        let filename = fields.next().context("missing review")?;
        let id = review_id(filename, folder)?;
        ensure!(
            fields.next().is_none() && bytes > 0 && seen.insert((partition, label, id)),
            "empty, nested or duplicate review"
        );
        inventory.add(partition, label, bytes, digest(file, bytes)?);
        Ok(())
    })?;
    inventory.check("train", 25_000, 2)?;
    inventory.check("test", 25_000, 2)?;
    inventory.check("unlabelled", 50_000, 0)?;
    ensure!(url_files == 4, "incomplete film metadata");
    inventory
        .measurements
        .insert("train_films", films[0].len() as u64);
    inventory
        .measurements
        .insert("test_films", films[1].len() as u64);
    let mut shared = 0;
    let mut shared_train = 0;
    let mut shared_test = 0;
    for (id, train_count) in &films[0] {
        if let Some(test_count) = films[1].get(id) {
            shared += 1;
            shared_train += train_count;
            shared_test += test_count;
        }
    }
    inventory.measurements.insert("shared_films", shared);
    inventory
        .measurements
        .insert("train_reviews_of_shared_films", shared_train);
    inventory
        .measurements
        .insert("test_reviews_of_shared_films", shared_test);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_ratings_inconsistent_with_the_supervision_track() -> Result<()> {
        assert_eq!(review_id("12499_10.txt", "pos")?, 12499);
        assert_eq!(review_id("49999_0.txt", "unsup")?, 49999);
        assert!(review_id("1_8.txt", "neg").is_err());
        assert!(review_id("1_3.txt", "unsup").is_err());
        assert!(review_id("12500_7.txt", "pos").is_err());
        Ok(())
    }
}
