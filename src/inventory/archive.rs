use anyhow::{Context, Result, ensure};
use std::collections::HashSet;
use std::io::{self, Read};
use tar::Archive;

const MAX_EXPANDED: u64 = 768 << 20;

/// Inspect regular files in place. The archive controls neither local paths
/// nor allocation sizes. Bound the whole stream, including skipped members.
pub(super) fn files(
    input: impl Read,
    mut visit: impl FnMut(&str, u64, &mut dyn Read) -> Result<()>,
) -> Result<()> {
    let mut archive = Archive::new(input.take(MAX_EXPANDED + 1));
    let mut seen = HashSet::new();
    for (i, entry) in archive.entries()?.enumerate() {
        ensure!(i < 110_000, "too many TAR members");
        let mut entry = entry?;
        let name = String::from_utf8(entry.path_bytes().into_owned())?;
        let kind = entry.header().entry_type();
        let path = name.strip_suffix('/').unwrap_or(&name);
        ensure!(
            !path.contains(['\\', ':', '\0'])
                && path.split('/').all(|s| !matches!(s, "" | "." | ".."))
                && (kind.is_file() || kind.is_dir())
                && seen.insert(path.to_owned()),
            "invalid or duplicate TAR member"
        );
        ensure!(entry.size() <= 128 << 20, "oversized TAR member");
        if kind.is_file() {
            visit(&name, entry.size(), &mut entry)
                .with_context(|| format!("inspecting TAR member {i}"))?;
        }
    }
    // Read through gzip's trailer even when TAR ends earlier.
    let mut tail = archive.into_inner();
    io::copy(&mut tail, &mut io::sink())?;
    ensure!(tail.limit() > 0, "expanded TAR exceeds inventory limit");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_duplicate_documents_and_links() -> Result<()> {
        for link in [false, true] {
            let mut archive = tar::Builder::new(Vec::new());
            let mut header = tar::Header::new_gnu();
            header.set_path("folder/doc")?;
            header.set_size(0);
            header.set_cksum();
            archive.append(&header, io::empty())?;
            if link {
                header.set_path("folder/link")?;
                header.set_entry_type(tar::EntryType::Symlink);
                header.set_link_name("doc")?;
                header.set_cksum();
            }
            archive.append(&header, io::empty())?;
            assert!(files(archive.into_inner()?.as_slice(), |_, _, _| Ok(())).is_err());
        }
        Ok(())
    }
}
