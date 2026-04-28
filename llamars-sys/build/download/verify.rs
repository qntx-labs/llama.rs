//! SHA-256 integrity verification for downloaded artefacts.

use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

use sha2::{Digest, Sha256};

const READ_BUF_BYTES: usize = 64 * 1024;

pub fn sha256(path: &Path, expected_hex: &str) -> Result<(), String> {
    if expected_hex.is_empty() {
        return Ok(());
    }
    let actual =
        compute(path).map_err(|err| format!("could not hash `{}`: {err}", path.display()))?;
    if !actual.eq_ignore_ascii_case(expected_hex) {
        return Err(format!(
            "checksum mismatch for `{}`: expected {expected_hex}, got {actual}",
            path.display()
        ));
    }
    Ok(())
}

fn compute(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0_u8; READ_BUF_BYTES];
    loop {
        match file.read(&mut buffer) {
            Ok(0) => break,
            Ok(n) => hasher.update(&buffer[..n]),
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(err) => return Err(err),
        }
    }
    Ok(format!("{:x}", hasher.finalize()))
}
