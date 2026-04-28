//! Network transport for prebuilt artefacts.
//!
//! Uses `ureq` for the HTTPS request with a generous timeout suited for large
//! binary downloads. Failures are surfaced verbatim because the build script
//! has no realistic recovery path beyond retrying on the user's behalf.

use std::fs::File;
use std::io::{self, BufWriter, Read, Write};
use std::path::Path;
use std::time::Duration;

const TIMEOUT_SECS: u64 = 1800;
const BUFFER_BYTES: usize = 64 * 1024;
const MAX_BODY_BYTES: u64 = 4 * 1024 * 1024 * 1024;

pub fn download(url: &str, dest: &Path) -> Result<(), String> {
    let agent = build_agent();
    let response = agent
        .get(url)
        .call()
        .map_err(|err| format!("HTTP request to `{url}` failed: {err}"))?;

    let status = response.status();
    if !status.is_success() {
        return Err(format!("HTTP status {status} when downloading `{url}`"));
    }

    let parent = dest
        .parent()
        .ok_or_else(|| format!("invalid destination path: {dest:?}"))?;
    std::fs::create_dir_all(parent).map_err(|err| format!("could not create cache dir: {err}"))?;

    let staging = dest.with_extension("partial");
    let file =
        File::create(&staging).map_err(|err| format!("could not create cache file: {err}"))?;
    let mut writer = BufWriter::new(file);

    let mut body = response.into_body();
    let mut reader = body.as_reader().take(MAX_BODY_BYTES);
    let mut buffer = vec![0_u8; BUFFER_BYTES];

    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => n,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(format!("read error while downloading `{url}`: {err}")),
        };
        writer
            .write_all(&buffer[..read])
            .map_err(|err| format!("write error: {err}"))?;
    }

    writer
        .flush()
        .map_err(|err| format!("flush error: {err}"))?;
    drop(writer);

    std::fs::rename(&staging, dest)
        .map_err(|err| format!("could not finalise cache file: {err}"))?;
    Ok(())
}

fn build_agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(TIMEOUT_SECS)))
        .https_only(true)
        .max_redirects(2)
        .build()
        .into()
}
