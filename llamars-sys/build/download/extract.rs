//! tar.zst archive extraction utilities.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

pub fn tar_zst(archive: &Path, dest: &Path) -> Result<(), String> {
    if dest.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(dest).map_err(|err| format!("could not create install dir: {err}"))?;

    let file = File::open(archive).map_err(|err| format!("could not open archive: {err}"))?;
    let reader = BufReader::new(file);
    let decoder = zstd::Decoder::new(reader)
        .map_err(|err| format!("could not initialise zstd decoder: {err}"))?;
    let mut archive = tar::Archive::new(decoder);
    archive
        .unpack(dest)
        .map_err(|err| format!("tar extraction failed: {err}"))?;
    Ok(())
}
