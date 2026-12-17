use crate::Artifact;
use anyhow::{Context, Result, bail, ensure};
use reqwest::blocking::Client;
use reqwest::header::{ACCEPT_ENCODING, CONTENT_RANGE, CONTENT_TYPE, RANGE};
use reqwest::{StatusCode, redirect::Policy};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::time::Duration;

pub(crate) fn client() -> Result<Client> {
    with_redirects(Policy::limited(8))
}

pub(crate) fn with_redirects(policy: Policy) -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!(
            "bench-atlas/",
            env!("CARGO_PKG_VERSION"),
            " (+https://github.com/dmoliveira/bench-atlas)"
        ))
        .https_only(true)
        .redirect(policy)
        .referer(false)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(1800))
        .build()?)
}

pub(crate) fn check(path: &Path, pin: &Artifact) -> Result<()> {
    let meta = path
        .symlink_metadata()
        .with_context(|| format!("missing {}", path.display()))?;
    ensure!(meta.is_file(), "{} is not a regular file", path.display());
    ensure!(
        meta.len() == pin.bytes,
        "{}: expected {} bytes, found {}",
        path.display(),
        pin.bytes,
        meta.len()
    );
    let mut digest = Sha256::new();
    io::copy(&mut File::open(path)?, &mut digest)?;
    ensure!(
        format!("{:x}", digest.finalize()) == pin.sha256,
        "{}: SHA-256 mismatch",
        path.display()
    );
    Ok(())
}

/// Read a bounded, independently pinned range. A provider may ignore a prefix
/// request (UCI does); never fall back to downloading a whole multi-GB file.
pub(crate) fn range(client: &Client, pin: &Artifact, start: u64, len: u64) -> Result<Vec<u8>> {
    let end = start.checked_add(len).context("range overflow")?;
    ensure!(len > 0 && end <= pin.bytes, "invalid sample range");
    let end = end - 1;
    let response = client
        .get(&pin.url)
        .header(ACCEPT_ENCODING, "identity")
        .header(RANGE, format!("bytes={start}-{end}"))
        .timeout(Duration::from_secs(120))
        .send()
        .map_err(reqwest::Error::without_url)?;
    match response.status() {
        StatusCode::PARTIAL_CONTENT => {
            let expected = format!("bytes {start}-{end}/{}", pin.bytes);
            ensure!(
                response
                    .headers()
                    .get(CONTENT_RANGE)
                    .and_then(|v| v.to_str().ok())
                    == Some(&expected)
                    && response.content_length().is_none_or(|n| n == len),
                "incorrect sample range; expected {expected}"
            );
        }
        StatusCode::OK if start == 0 => {
            ensure!(
                response.content_length().is_none_or(|n| n == pin.bytes),
                "source size changed"
            );
        }
        status => bail!("sample range unavailable: HTTP {status}"),
    }
    let mut data = Vec::with_capacity(len.try_into()?);
    response
        .take(len)
        .read_to_end(&mut data)
        .map_err(|_| anyhow::anyhow!("sample transfer interrupted"))?;
    ensure!(data.len() as u64 == len, "truncated sample range");
    Ok(data)
}

// A full 200 response to a Range request is a restart, never an append.
fn request(client: &Client, pin: &Artifact, part: &Path) -> Result<()> {
    let offset = if part.try_exists()? {
        part.metadata()?.len()
    } else {
        0
    };
    let mut req = client.get(&pin.url).header(ACCEPT_ENCODING, "identity");
    if offset > 0 {
        req = req.header(RANGE, format!("bytes={offset}-"));
    }
    let mut res = req.send().map_err(reqwest::Error::without_url)?;
    let start = match res.status() {
        StatusCode::OK => 0,
        StatusCode::PARTIAL_CONTENT if offset > 0 => {
            let expected = format!("bytes {offset}-{}/{}", pin.bytes - 1, pin.bytes);
            ensure!(
                res.headers()
                    .get(CONTENT_RANGE)
                    .and_then(|v| v.to_str().ok())
                    == Some(&expected),
                "invalid Content-Range; expected {expected}"
            );
            offset
        }
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            bail!("provider requires access; check the source terms and sign in with the provider")
        }
        status if status.is_server_error() => {
            return Err(res.error_for_status().unwrap_err().without_url().into());
        }
        status => bail!("unexpected HTTP {status}"),
    };
    if let Some(mime) = res.headers().get(CONTENT_TYPE) {
        let mime = mime.to_str()?.to_ascii_lowercase();
        ensure!(
            !mime.contains("html"),
            "provider returned HTML instead of the artifact"
        );
    }
    if let Some(bytes) = res.content_length() {
        ensure!(
            bytes == pin.bytes - start,
            "unexpected response length {bytes}; expected {}",
            pin.bytes - start
        );
    }
    let mut file = File::options()
        .create(true)
        .write(true)
        .append(start > 0)
        .truncate(start == 0)
        .open(part)?;
    let mut written = start;
    let mut buffer = vec![0; 128 * 1024];
    loop {
        let count = res.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        ensure!(
            (count as u64) <= pin.bytes - written,
            "response exceeds pinned size"
        );
        if written == 0 {
            let prefix = String::from_utf8_lossy(&buffer[..count.min(128)])
                .trim_start()
                .to_ascii_lowercase();
            ensure!(
                !prefix.starts_with("<!doctype html") && !prefix.starts_with("<html"),
                "unexpected HTML body"
            );
        }
        file.write_all(&buffer[..count])?;
        written += count as u64;
    }
    if written < pin.bytes {
        return Err(io::Error::new(io::ErrorKind::UnexpectedEof, "truncated download").into());
    }
    file.sync_all()?;
    Ok(())
}

pub(crate) fn temporary(err: &anyhow::Error) -> bool {
    if let Some(http) = err.downcast_ref::<reqwest::Error>() {
        return http.is_timeout()
            || http.is_connect()
            || http.status().is_some_and(|s| s.is_server_error());
    }
    err.downcast_ref::<io::Error>().is_some_and(|e| {
        matches!(
            e.kind(),
            io::ErrorKind::UnexpectedEof
                | io::ErrorKind::ConnectionReset
                | io::ErrorKind::ConnectionAborted
                | io::ErrorKind::TimedOut
                | io::ErrorKind::Other
        )
    })
}

/// Caller holds the per-revision lock. The final name appears only after digest verification.
pub(crate) fn fetch(client: &Client, pin: &Artifact, dest: &Path) -> Result<()> {
    let mut partial_name = dest.as_os_str().to_owned();
    partial_name.push(".part");
    let part = std::path::PathBuf::from(partial_name);
    match part.symlink_metadata() {
        Ok(meta) => {
            ensure!(meta.is_file(), "invalid partial file");
            if meta.len() >= pin.bytes {
                if check(&part, pin).is_ok() {
                    fs::rename(&part, dest)?;
                    return Ok(());
                }
                fs::remove_file(&part)?;
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e.into()),
    }
    for attempt in 0..3 {
        let resumed = part.metadata().is_ok_and(|m| m.len() > 0);
        if let Err(e) = request(client, pin, &part) {
            if attempt == 2 || !temporary(&e) {
                return Err(e);
            }
            std::thread::sleep(Duration::from_millis(300 << attempt));
            continue;
        }
        if let Err(e) = check(&part, pin) {
            fs::remove_file(&part)?;
            // A stale prefix may belong to an earlier revision. Retry once from byte zero.
            if resumed && attempt < 2 {
                continue;
            }
            return Err(e);
        }
        fs::rename(&part, dest)?;
        return Ok(());
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::BufRead;
    use std::net::TcpListener;

    // Only tests use a loopback HTTP client. Production restricts every redirect to HTTPS.
    fn serve(response: &'static str) -> Result<(Artifact, std::thread::JoinHandle<String>)> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let pin = Artifact {
            url: format!("http://{}/fixture", listener.local_addr()?),
            bytes: 6,
            sha256: format!("{:x}", Sha256::digest(b"abcdef")),
        };
        let thread = std::thread::spawn(move || {
            let (mut socket, _) = listener.accept().unwrap();
            socket
                .set_read_timeout(Some(Duration::from_secs(3)))
                .unwrap();
            let lines = io::BufReader::new(&socket)
                .lines()
                .map_while(Result::ok)
                .take_while(|l| !l.is_empty())
                .collect::<Vec<_>>();
            socket.write_all(response.as_bytes()).unwrap();
            lines.join("\n").to_ascii_lowercase()
        });
        Ok((pin, thread))
    }

    #[test]
    fn prefix_stops_at_budget_and_nonzero_ranges_require_exact_offsets() -> Result<()> {
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()?;
        let full = "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nabcdef";
        let (pin, server) = serve(full)?;
        assert_eq!(range(&client, &pin, 0, 3)?, b"abc");
        assert!(server.join().unwrap().contains("range: bytes=0-2"));
        for response in [
            full,
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-2/6\r\nContent-Length: 3\r\n\r\nabc",
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nConnection: close\r\n\r\nde",
        ] {
            let (pin, server) = serve(response)?;
            assert!(range(&client, &pin, 3, 3).is_err());
            server.join().unwrap();
        }
        Ok(())
    }

    #[test]
    fn resumes_or_restarts_without_mixing_bodies() -> Result<()> {
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()?;
        for response in [
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 3-5/6\r\nContent-Length: 3\r\n\r\ndef",
            "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nabcdef",
        ] {
            let (pin, server) = serve(response)?;
            let temp = tempfile::tempdir()?;
            let dest = temp.path().join("example");
            fs::write(temp.path().join("example.part"), b"abc")?;
            fetch(&client, &pin, &dest)?;
            assert!(server.join().unwrap().contains("range: bytes=3-"));
            assert_eq!(fs::read(dest)?, b"abcdef");
        }
        Ok(())
    }

    #[test]
    fn rejects_wrong_ranges_html_and_bad_digests_before_commit() -> Result<()> {
        let client = Client::builder()
            .no_proxy()
            .timeout(Duration::from_secs(3))
            .build()?;
        for response in [
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-2/6\r\nContent-Length: 3\r\n\r\ndef",
            "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: 6\r\n\r\nabcdef",
            "HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nabcdeg",
            "HTTP/1.1 200 OK\r\nContent-Length: 7\r\n\r\nabcdefg",
        ] {
            let (pin, server) = serve(response)?;
            let temp = tempfile::tempdir()?;
            let dest = temp.path().join("example");
            if response.starts_with("HTTP/1.1 206") {
                fs::write(temp.path().join("example.part"), b"abc")?;
            }
            assert!(fetch(&client, &pin, &dest).is_err());
            server.join().unwrap();
            assert!(!dest.exists());
        }
        Ok(())
    }
}
