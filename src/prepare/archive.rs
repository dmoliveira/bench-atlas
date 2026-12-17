use anyhow::{Result, ensure};
use std::io::{Read, Seek};
use zip::ZipArchive;

/// Only exact, reviewed members are read. Nothing from an archive becomes a path
/// on disk. Reject unsafe names anywhere, including in a nested ZIP.
pub(super) fn archive<R: Read + Seek>(reader: R) -> Result<ZipArchive<R>> {
    let mut zip = ZipArchive::new(reader)?;
    for i in 0..zip.len() {
        let entry = zip.by_index_raw(i)?;
        let name = entry.name()?;
        ensure!(
            entry.enclosed_name().is_some()
                && !entry.is_symlink()
                && !name.contains(['\\', ':'])
                && !name.split('/').any(|s| s == ".."),
            "unsafe archive entry"
        );
    }
    Ok(zip)
}

pub(super) fn member<'a, R: Read + Seek>(
    archive: &'a mut ZipArchive<R>,
    name: &str,
    limit: u64,
) -> Result<impl Read + 'a> {
    let entry = archive.by_name(name)?;
    ensure!(
        entry.is_file() && entry.size() <= limit,
        "unexpected archive member: {name}"
    );
    Ok(entry.take(limit + 1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use zip::{ZipWriter, write::SimpleFileOptions};

    #[test]
    fn rejects_unsafe_sibling_and_oversized_member() -> Result<()> {
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("samples.csv", SimpleFileOptions::default())?;
        zip.write_all(b"a,b\n1,2\n")?;
        let bytes = zip.finish()?.into_inner();
        let mut ok = archive(Cursor::new(&bytes))?;
        assert!(member(&mut ok, "samples.csv", 4).is_err());
        assert!(archive(Cursor::new(b"not a zip")).is_err());
        let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file("samples.csv", SimpleFileOptions::default())?;
        zip.start_file("../escape", SimpleFileOptions::default())?;
        assert!(archive(zip.finish()?).is_err());
        Ok(())
    }
}
