//! Preserve official membership and within-partition archive order. Both
//! archives put test documents first; source ordinals always start with train.
use super::{Kind, Table, split::Split};
use crate::{Receipt, inventory};
use anyhow::{Context, Result, ensure};
use csv::StringRecord;
use flate2::read::GzDecoder;
use std::collections::BTreeSet;
use std::fs::File;
use std::io::BufReader;

struct Document {
    label: String,
    text: String,
    original: Option<String>,
}

fn build(train: Vec<Document>, test: Vec<Document>, news: bool) -> Result<(Table, Split)> {
    let names: Vec<_> = train
        .iter()
        .map(|d| d.label.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let (unit, method) = if news {
        (
            "topic (1–20)",
            "official by-date split · headers, footers and quotes removed",
        )
    } else {
        (
            "sentiment (1 negative, 2 positive)",
            "official labelled reviews · unlabelled pool excluded",
        )
    };
    let rows = train.len() + test.len();
    let split = Split::official(rows, train.len(), method)?;
    let capacity = train.iter().chain(&test).map(|d| d.text.len() + 8).sum();
    let mut table = Table::with_capacity(["text", "target"], Kind::Integer, true, unit, capacity)?;
    table.fields[0].kind = Kind::Text;
    table.original_posts = news.then(|| Vec::with_capacity(rows));
    let mut row = StringRecord::new();
    for doc in train.into_iter().chain(test) {
        let class = names
            .binary_search(&doc.label)
            .ok()
            .context("topic absent from training")?
            + 1;
        row.clear();
        row.push_field(&doc.text);
        row.push_field(&class.to_string());
        table.push(&row)?;
        if let Some(posts) = &mut table.original_posts {
            posts.push(doc.original.context("missing original post")?);
        }
    }
    table.class_names = names;
    Ok((table, split))
}

pub(super) fn load(receipt: &Receipt) -> Result<(Table, Split)> {
    let file = receipt.files.first().context("missing text archive")?;
    let input = GzDecoder::new(BufReader::new(File::open(&file.path)?));
    let news = receipt.id == "news";
    let (mut train, mut test) = (Vec::new(), Vec::new());
    let mut push = |part: &str, doc: Document| -> Result<()> {
        match part {
            "train" => train.push(doc),
            "test" => test.push(doc),
            _ => anyhow::bail!("non-supervised partition"),
        }
        Ok(())
    };
    if news {
        inventory::news_documents(input, |part, topic, bytes| {
            push(
                part,
                Document {
                    label: topic.to_owned(),
                    text: inventory::clean_newsgroup(bytes),
                    original: Some(bytes.iter().copied().map(char::from).collect()),
                },
            )
        })?;
    } else {
        inventory::imdb_documents(
            input,
            |part, label, bytes, file| {
                let Some(label) = label else { return Ok(()) };
                let mut text = String::with_capacity(bytes as usize);
                file.read_to_string(&mut text)?;
                ensure!(text.len() as u64 == bytes, "truncated review");
                push(
                    part,
                    Document {
                        label: label.to_owned(),
                        text,
                        original: None,
                    },
                )
            },
            |_, _| Ok(()),
        )?;
    }
    let expected = if news {
        (11_314, 7_532, 20)
    } else {
        (25_000, 25_000, 2)
    };
    let (table, split) = build(train, test, news)?;
    ensure!(
        (split.train.len(), split.test.len(), table.class_names.len()) == expected,
        "incorrect text partitions"
    );
    Ok((table, split))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(label: &str, text: &str) -> Document {
        Document {
            label: label.into(),
            text: text.into(),
            original: Some(format!("From: sender\n\n{text}")),
        }
    }

    #[test]
    fn preserves_empty_and_multiline_examples_and_uses_only_training_classes() -> Result<()> {
        let (t, s) = build(
            vec![doc("z", ""), doc("a", "one,\n\"two\"")],
            vec![doc("z", "post")],
            true,
        )?;
        assert_eq!(t.class_names, ["a", "z"]);
        assert_eq!(t.fields[0].missing, 0);
        assert_eq!(s.test, [2]);
        let csv = [t.header(), t.row(0), t.row(1), t.row(2)].concat();
        let rows: Vec<_> = csv::Reader::from_reader(csv.as_slice())
            .into_records()
            .collect::<Result<_, _>>()?;
        assert_eq!(rows.len(), 3);
        assert_eq!(&rows[0][0], "");
        assert_eq!(&rows[0][1], "2");
        assert_eq!(&rows[1][0], "one,\n\"two\"");
        assert_eq!(&rows[1][1], "1");
        assert!(!String::from_utf8(csv)?.contains("From:"));
        assert!(build(vec![doc("a", "known")], vec![doc("new", "unknown")], true).is_err());
        Ok(())
    }
}
