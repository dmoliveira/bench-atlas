use super::{Scan, archive};
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::io::{BufReader, Read};

const CIFAR_NAMES: [&str; 10] = [
    "airplane",
    "automobile",
    "bird",
    "cat",
    "deer",
    "dog",
    "frog",
    "horse",
    "ship",
    "truck",
];
const CIFAR_ROW: usize = 1 + 3 * 32 * 32;

pub(super) fn cifar(input: impl Read, inventory: &mut Scan) -> Result<()> {
    let mut names = String::new();
    let mut channel_sum = [0_u64; 3];
    archive::files(input, |path, bytes, file| {
        let file_name = path
            .strip_prefix("cifar-10-batches-bin/")
            .context("wrong CIFAR edition")?;
        let part = match file_name {
            "batches.meta.txt" => {
                ensure!(bytes < 1024, "unexpected CIFAR dictionary");
                file.read_to_string(&mut names)?;
                return Ok(());
            }
            "readme.html" => return Ok(()),
            "test_batch.bin" => "test",
            "data_batch_1.bin" | "data_batch_2.bin" | "data_batch_3.bin" | "data_batch_4.bin"
            | "data_batch_5.bin" => "train",
            _ => anyhow::bail!("unexpected CIFAR file"),
        };
        ensure!(
            bytes == 10_000 * CIFAR_ROW as u64,
            "incorrect CIFAR batch size"
        );
        let mut data = BufReader::with_capacity(128 << 10, file);
        let mut row = [0; CIFAR_ROW];
        for _ in 0..10_000 {
            data.read_exact(&mut row)?;
            let name = CIFAR_NAMES
                .get(row[0] as usize)
                .context("invalid CIFAR label")?;
            inventory.add(
                part,
                Some(name),
                CIFAR_ROW as u64,
                Sha256::digest(&row[1..]).into(),
            );
            for (sum, plane) in channel_sum.iter_mut().zip(row[1..].as_chunks::<1024>().0) {
                *sum += plane.iter().map(|&x| u64::from(x)).sum::<u64>();
            }
        }
        Ok(())
    })?;
    // The official binary archive ends its dictionary with two line feeds.
    // Internal empty lines still change the label index and must be rejected.
    ensure!(
        names.trim_end_matches(['\r', '\n']).lines().eq(CIFAR_NAMES),
        "CIFAR label order changed"
    );
    for (name, rows) in [("train", 50_000), ("test", 10_000)] {
        inventory.check(name, rows, 10)?;
        ensure!(
            inventory.partitions[name]
                .counts
                .values()
                .all(|&n| n == rows / 10),
            "unbalanced CIFAR classes"
        );
    }
    for (name, sum) in ["red_sum", "green_sum", "blue_sum"]
        .into_iter()
        .zip(channel_sum)
    {
        inventory.measurements.insert(name, sum);
    }
    Ok(())
}

fn digit_pixels(row: &csv::StringRecord) -> Result<[u8; 64]> {
    ensure!(
        row.len() == 65 && row[64].len() == 1 && row[64].as_bytes()[0].is_ascii_digit(),
        "invalid digit row"
    );
    let mut pixels = [0; 64];
    for (dest, pixel) in pixels.iter_mut().zip(row.iter()) {
        let x = pixel.parse::<u8>()?;
        ensure!(x <= 16, "invalid digit intensity");
        *dest = x;
    }
    Ok(pixels)
}

/// The inventory and clustering track must decode the same 64 pixels in the
/// same order. The final column never enters the pixel array.
pub(crate) fn digit_rows(input: impl Read, mut visit: impl FnMut([u8; 64], u8, u64)) -> Result<()> {
    let mut csv = csv::ReaderBuilder::new()
        .has_headers(false)
        .from_reader(input.take(1 << 20));
    let mut row = csv::StringRecord::new();
    let mut start = 0;
    while csv.read_record(&mut row)? {
        let pixels = digit_pixels(&row)?;
        visit(pixels, row[64].parse()?, csv.position().byte() - start);
        start = csv.position().byte();
    }
    ensure!(
        csv.position().record() == 1797,
        "unexpected Digits row count"
    );
    Ok(())
}

pub(super) fn digits(input: impl Read, inventory: &mut Scan) -> Result<()> {
    let mut zero_pixels = 0;
    digit_rows(input, |pixels, label, bytes| {
        zero_pixels += pixels.iter().filter(|&&x| x == 0).count() as u64;
        inventory.add(
            "all",
            Some(&label.to_string()),
            bytes,
            Sha256::digest(pixels).into(),
        );
    })?;
    inventory.check("all", 1797, 10)?;
    inventory.measurements.insert("zero_pixels", zero_pixels);
    inventory.measurements.insert("pixels", 1797 * 64);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn digits_use_distinct_pixel_and_label_ranges() -> Result<()> {
        let mut row = vec!["16"; 65];
        assert!(digit_pixels(&row.clone().into()).is_err());
        row[64] = "0";
        assert_eq!(digit_pixels(&row.clone().into())?, [16; 64]);
        row[0] = "17";
        assert!(digit_pixels(&row.into()).is_err());
        Ok(())
    }
}
