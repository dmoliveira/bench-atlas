use super::{ContentAudit, Scan, archive, digest};
use anyhow::{Context, Result, ensure};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read};

#[derive(Debug, Serialize)]
pub struct CleaningAudit {
    pub method: &'static str,
    /// Length-prefixed UTF-8 documents in original TAR order.
    pub utf8_sha256: String,
    pub blank_train: usize,
    pub blank_test: usize,
    pub nonblank_test_records_matching_train: usize,
    pub content: ContentAudit,
}

fn space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

pub(crate) fn blank(text: &str) -> bool {
    text.trim_matches(space).is_empty()
}

/// Interpret a by-date document as Latin-1 and apply the scikit-learn 1.8
/// header, footer and quote heuristics, in that order. Keep blank results.
pub fn clean_newsgroup(raw: &[u8]) -> String {
    let Some(end) = raw.windows(2).position(|pair| pair == b"\n\n") else {
        return String::new();
    };
    let body: String = raw[end + 2..].iter().copied().map(char::from).collect();
    // Only trim the body when a signature boundary has actually been found.
    let trimmed = body.trim_matches(space);
    let lines: Vec<_> = trimmed.split('\n').collect();
    let before_footer = lines
        .iter()
        .rposition(|s| s.trim_matches(space).trim_matches('-').is_empty());
    let retained = match before_footer {
        Some(i) if i > 0 => lines[..i].join("\n"),
        _ => body,
    };
    retained
        .split('\n')
        .filter(|line| {
            !["In article", "Quoted from", "|", ">"]
                .iter()
                .any(|tag| line.starts_with(tag))
                && !["writes in", "writes:", "wrote:", "says:", "said:"]
                    .iter()
                    .any(|tag| line.contains(tag))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The partition and topic are metadata. The original message bytes alone
/// go to the cleaner, and the source filename is never a model input.
pub(crate) fn news_documents(
    input: impl Read,
    mut visit: impl FnMut(&'static str, &str, &[u8]) -> Result<()>,
) -> Result<()> {
    let mut raw = Vec::new();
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
            number.parse::<u32>().is_ok()
                && fields.next().is_none()
                && (1..=1 << 20).contains(&bytes),
            "invalid newsgroup document"
        );
        raw.clear();
        file.read_to_end(&mut raw)?;
        ensure!(raw.len() as u64 == bytes, "truncated newsgroup document");
        visit(part, topic, &raw)
    })
}

pub(super) fn news(input: impl Read, inventory: &mut Scan) -> Result<CleaningAudit> {
    let mut longest = 0;
    let mut cleaned = Scan::default();
    let mut blanks = [0; 2];
    let mut blank_hashes = HashSet::new();
    let mut ordered = Sha256::new();
    news_documents(input, |part, topic, raw| {
        let bytes = raw.len() as u64;
        inventory.add(part, Some(topic), bytes, Sha256::digest(raw).into());
        let body = clean_newsgroup(raw);
        let hash: [u8; 32] = Sha256::digest(body.as_bytes()).into();
        if blank(&body) {
            blanks[usize::from(part == "test")] += 1;
            blank_hashes.insert(hash);
        }
        let len = body.len() as u64;
        ordered.update(len.to_be_bytes());
        ordered.update(body.as_bytes());
        cleaned.add(part, Some(topic), len, hash);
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
    let nonblank_test_records_matching_train = cleaned
        .index
        .iter()
        .filter(|(hash, v)| v.train && !blank_hashes.contains(*hash))
        .map(|(_, v)| v.test)
        .sum();
    Ok(CleaningAudit {
        method: "scikit-learn 1.8.0 · Latin-1, remove headers, footers, quotes",
        utf8_sha256: format!("{:x}", ordered.finalize()),
        blank_train: blanks[0],
        blank_test: blanks[1],
        nonblank_test_records_matching_train,
        content: cleaned.summarize(),
    })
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

/// Consumers may skip the unlabelled pool and URL lists without decoding them.
pub(crate) fn imdb_documents(
    input: impl Read,
    mut visit: impl FnMut(&'static str, Option<&'static str>, u64, &mut dyn Read) -> Result<()>,
    mut urls: impl FnMut(usize, &mut dyn Read) -> Result<()>,
) -> Result<()> {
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
                return urls(index, file);
            }
            "labeledBow.feat" | "unsupBow.feat" | "urls_unsup.txt" => return Ok(()),
            _ => anyhow::bail!("unknown IMDb member"),
        };
        let filename = fields.next().context("missing review")?;
        let id = review_id(filename, folder)?;
        ensure!(
            fields.next().is_none()
                && (1..=1 << 20).contains(&bytes)
                && seen.insert((partition, label, id)),
            "invalid or duplicate review"
        );
        visit(partition, label, bytes, file)
    })?;
    ensure!(url_files == 4, "incomplete film metadata");
    Ok(())
}

pub(super) fn imdb(input: impl Read, inventory: &mut Scan) -> Result<()> {
    let mut films = [HashMap::new(), HashMap::new()];
    imdb_documents(
        input,
        |partition, label, bytes, file| {
            inventory.add(partition, label, bytes, digest(file, bytes)?);
            Ok(())
        },
        |index, file| film_ids(file, &mut films[index]),
    )?;
    inventory.check("train", 25_000, 2)?;
    inventory.check("test", 25_000, 2)?;
    inventory.check("unlabelled", 50_000, 0)?;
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

    #[test]
    fn cleaning_keeps_latin1_and_blank_posts_without_leaking_headers() {
        assert_eq!(
            clean_newsgroup(b"Subject: topic\n\nIn article X\n>body\nCaf\xe9\n--\nAuthor"),
            "Café"
        );
        assert_eq!(clean_newsgroup(b"no separator"), "");
        assert_eq!(clean_newsgroup(b"X\n\nsomeone writes:\n|quoted\n"), "");
        assert_eq!(
            clean_newsgroup(b"X\n\n first\nsecond\n"),
            " first\nsecond\n"
        );
        assert_eq!(
            clean_newsgroup(b"X\n\nquoted prefix\n\nlast paragraph"),
            "quoted prefix"
        );
    }
}
