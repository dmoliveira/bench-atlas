//! Competition credentials are used only for the initial request to Kaggle.
//! Signed redirect URLs, response bodies and secrets never enter diagnostics.
use crate::transfer;
use anyhow::{Context, Result, bail, ensure};
use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::header::{ACCEPT_ENCODING, AUTHORIZATION, HeaderValue, LOCATION, RANGE};
use reqwest::{StatusCode, Url, redirect::Policy};
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const KEY: &str = "KAGGLE_API_TOKEN";
const WEB10K: &str = "MSLR_WEB10K_URL";
const LIMIT: u64 = 65536;

fn read_optional(path: &Path) -> Result<Option<String>> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => bail!("cannot open the local credential file"),
    };
    let mut text = String::new();
    ensure!(
        file.metadata()?.is_file(),
        "expected a regular credential file"
    );
    file.take(LIMIT + 1)
        .read_to_string(&mut text)
        .context("cannot read the local credential file")?;
    ensure!(text.len() <= LIMIT as usize, "oversized credential file");
    Ok(Some(text))
}

// Read only one key. Never source a shell file or expand variable references.
fn dotenv<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    text.lines().find_map(|line| {
        let line = line.trim();
        let (name, value) = line
            .strip_prefix("export ")
            .unwrap_or(line)
            .split_once('=')?;
        if name.trim() != key {
            return None;
        }
        let value = value.trim();
        for q in ['\'', '"'] {
            if let Some(inner) = value.strip_prefix(q).and_then(|s| s.strip_suffix(q)) {
                return Some(inner);
            }
        }
        Some(value)
    })
}

fn bearer(value: &str) -> Result<HeaderValue> {
    let value = value.trim();
    ensure!(
        !value.is_empty() && value.bytes().all(|b| b.is_ascii_graphic()),
        "invalid KAGGLE_API_TOKEN; use the token alone on one line"
    );
    let mut header = HeaderValue::from_str(&format!("Bearer {value}"))?;
    header.set_sensitive(true);
    Ok(header)
}

fn setting(key: &str) -> Result<Option<String>> {
    if let Some(value) = env::var_os(key) {
        return Ok(Some(
            value
                .into_string()
                .map_err(|_| anyhow::anyhow!("invalid {key}"))?,
        ));
    }
    Ok(read_optional(Path::new(".env"))?.and_then(|text| dotenv(&text, key).map(str::to_owned)))
}

fn credentials() -> Result<Option<HeaderValue>> {
    if let Some(token) = setting(KEY)? {
        return bearer(&token).map(Some);
    }
    let dir = env::var_os("KAGGLE_CONFIG_DIR")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".kaggle")));
    if let Some(dir) = dir
        && let Some(token) = read_optional(&dir.join("access_token"))?
    {
        return bearer(&token).map(Some);
    }
    Ok(None)
}

pub(crate) fn kaggle_url(slug: &str) -> String {
    format!("https://api.kaggle.com/v1/competitions/data/download-all/{slug}")
}

pub(crate) fn missing() -> &'static str {
    "set KAGGLE_API_TOKEN in the environment or .env, or use ~/.kaggle/access_token (https://www.kaggle.com/settings/api)"
}

fn send(request: RequestBuilder, probe: bool) -> Result<Response> {
    let mut request = request.header(ACCEPT_ENCODING, "identity");
    if probe {
        request = request
            .header(RANGE, "bytes=0-15")
            .timeout(std::time::Duration::from_secs(30));
    }
    Ok(request.send().map_err(reqwest::Error::without_url)?)
}

fn redirect(value: &HeaderValue) -> Result<Url> {
    let url = Url::parse(value.to_str().context("invalid Kaggle redirect")?)
        .context("invalid Kaggle redirect")?;
    ensure!(
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && url.host_str().is_some_and(|host| {
                host.ends_with(".googleapis.com")
                    || host.ends_with(".kaggle.com")
                    || host.ends_with(".kaggleusercontent.com")
            }),
        "unexpected Kaggle download host"
    );
    Ok(url)
}

// No Debug or Serialize: either variant can contain a secret.
pub(crate) enum Account<'a> {
    Kaggle(&'a str, HeaderValue),
    Microsoft(Url),
}

fn microsoft_url(value: &str) -> Result<Url> {
    let url = Url::parse(value).map_err(|_| anyhow::anyhow!("invalid {WEB10K}"))?;
    ensure!(
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && url.host_str().is_some_and(|h| {
                matches!(h, "onedrive.live.com" | "1drv.ms" | "api.onedrive.com")
                    || h.ends_with(".1drv.com")
                    || h.ends_with(".sharepoint.com")
            }),
        "expected an HTTPS OneDrive download link in {WEB10K}"
    );
    Ok(url)
}

impl<'a> Account<'a> {
    pub fn load(slug: Option<&'a str>) -> Result<Option<Self>> {
        if let Some(slug) = slug {
            return Ok(credentials()?.map(|key| Self::Kaggle(slug, key)));
        }
        setting(WEB10K)?
            .map(|v| microsoft_url(&v).map(Self::Microsoft))
            .transpose()
    }

    pub fn request(&self, client: &Client, probe: bool) -> Result<Response> {
        match self {
            Self::Kaggle(slug, key) => {
                let api = transfer::with_redirects(Policy::none())?;
                download(api.get(kaggle_url(slug)), client, slug, key, probe)
            }
            Self::Microsoft(url) => {
                let response = send(client.get(url.clone()), probe)?;
                ensure!(
                    response.status() == StatusCode::OK
                        || (probe && response.status() == StatusCode::PARTIAL_CONTENT),
                    "OneDrive HTTP {}; refresh {WEB10K} or import the original WEB10K ZIP",
                    response.status()
                );
                if let Some(mime) = response.headers().get(reqwest::header::CONTENT_TYPE) {
                    let mime = mime.to_str()?.to_ascii_lowercase();
                    ensure!(
                        !mime.contains("html")
                            && !mime.contains("json")
                            && !mime.starts_with("text/"),
                        "OneDrive returned a page; use the direct ZIP link or a local file"
                    );
                }
                Ok(response)
            }
        }
    }
}

fn download(
    api: RequestBuilder,
    client: &Client,
    slug: &str,
    key: &HeaderValue,
    probe: bool,
) -> Result<Response> {
    let response = send(api.header(AUTHORIZATION, key.clone()), probe)?;
    let response = if response.status().is_redirection() {
        let target = redirect(
            response
                .headers()
                .get(LOCATION)
                .context("missing Kaggle redirect")?,
        )?;
        // The storage request uses a separate, unauthenticated client.
        send(client.get(target), probe)?
    } else {
        response
    };
    validate(response, slug, probe)
}

fn validate(response: Response, slug: &str, probe: bool) -> Result<Response> {
    match response.status() {
        StatusCode::OK => {}
        StatusCode::PARTIAL_CONTENT if probe => {}
        StatusCode::UNAUTHORIZED => {
            bail!("Kaggle 401: check KAGGLE_API_TOKEN at https://www.kaggle.com/settings/api")
        }
        StatusCode::FORBIDDEN => bail!(
            "Kaggle 403: check account access and competition rules at https://www.kaggle.com/competitions/{slug}/rules"
        ),
        StatusCode::TOO_MANY_REQUESTS => bail!("Kaggle 429: rate limited; retry later"),
        status if status.is_server_error() => {
            return Err(response
                .error_for_status()
                .unwrap_err()
                .without_url()
                .into());
        }
        status => bail!("Kaggle download returned HTTP {status}"),
    }
    if let Some(mime) = response.headers().get(reqwest::header::CONTENT_TYPE) {
        let mime = mime.to_str()?.to_ascii_lowercase();
        ensure!(
            !mime.contains("html") && !mime.contains("json") && !mime.starts_with("text/"),
            "Kaggle did not send an archive; check the account and competition rules"
        );
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;

    #[test]
    fn probes_with_bearer_and_never_echoes_rejected_response_bodies() -> Result<()> {
        let client = Client::builder()
            .no_proxy()
            .redirect(Policy::none())
            .build()?;
        for (code, outcome) in [
            (206, "ok"),
            (401, "KAGGLE_API_TOKEN"),
            (403, "/ames/rules"),
            (429, "rate limited"),
        ] {
            let listener = TcpListener::bind("127.0.0.1:0")?;
            let endpoint = format!("http://{}/test", listener.local_addr()?);
            let fixture = std::thread::spawn(move || -> io::Result<_> {
                let (mut socket, _) = listener.accept()?;
                socket.set_read_timeout(Some(std::time::Duration::from_secs(3)))?;
                let headers = BufReader::new(&socket)
                    .lines()
                    .map_while(Result::ok)
                    .take_while(|line| !line.is_empty())
                    .collect::<Vec<_>>();
                let body = if code == 206 {
                    "PK\x03\x04test-archive"
                } else {
                    "do-not-log"
                };
                write!(
                    socket,
                    "HTTP/1.1 {code} Test\r\nContent-Range: bytes 0-15/499\r\nContent-Length: {}\r\n\r\n{body}",
                    body.len()
                )?;
                Ok(headers.join("\n").to_ascii_lowercase())
            });
            let response = download(
                client.get(endpoint),
                &client,
                "ames",
                &bearer("fixture")?,
                true,
            );
            let headers = fixture.join().unwrap()?;
            assert!(
                headers.contains("authorization: bearer fixture")
                    && headers.contains("range: bytes=0-15")
            );
            if code == 206 {
                assert_eq!(crate::access::prefix(response?, None, true)?, Some(499));
            } else {
                let message = format!("{:#}", response.unwrap_err());
                assert!(message.contains(outcome));
                assert!(!message.contains("do-not-log") && !message.contains("fixture"));
            }
        }
        Ok(())
    }

    #[test]
    fn reads_only_the_requested_value_and_redacts_it() -> Result<()> {
        let token = dotenv(
            "# KAGGLE_API_TOKEN=old\nOTHER=ignored\nexport KAGGLE_API_TOKEN='test-value'\n",
            KEY,
        )
        .unwrap();
        assert_eq!(token, "test-value");
        let header = bearer(token)?;
        assert!(header.is_sensitive());
        assert!(!format!("{header:?}").contains(token));
        assert!(bearer("abc\nbad-header").is_err());
        assert!(dotenv("export OTHER=value\n", KEY).is_none());
        let text = "KAGGLE_API_TOKEN=test-value\nMSLR_WEB10K_URL=https://public.dm.files.1drv.com/file?sig=abc==";
        let url = microsoft_url(dotenv(text, WEB10K).unwrap())?;
        assert_eq!(url.query(), Some("sig=abc=="));
        let err = microsoft_url("https://onedrive.live.com.example.org/?sig=secret").unwrap_err();
        assert!(!format!("{err:#}").contains("secret"));
        Ok(())
    }

    #[test]
    fn only_accepts_https_storage_redirects_and_redacts_errors() -> Result<()> {
        redirect(&HeaderValue::from_static(
            "https://storage.googleapis.com/files?signature=example",
        ))?;
        for value in [
            "http://storage.googleapis.com/",
            "https://kaggle.com.example.org/",
            "https://key@storage.googleapis.com/",
            "https://example.org/?signature=example",
        ] {
            let error = redirect(&HeaderValue::from_str(value)?).unwrap_err();
            assert!(!format!("{error:#}").contains("example"));
        }
        Ok(())
    }
}
