//! Prebuilt binary acquisition pipeline.
//!
//! Resolves the dist entry that matches the current target/backend, fetches
//! the artefact from the configured CDN, verifies its SHA-256 checksum, and
//! extracts it into the build's `OUT_DIR` so the linker can find the library.

mod extract;
mod fetch;
mod resolve;
mod verify;

use std::env;
use std::path::PathBuf;

use super::feature::{self, Backend};
use super::link;
use super::log;
use super::vars;

pub fn run() -> Result<(), String> {
    if should_skip() {
        log::info!("download skipped via environment variable");
        return Ok(());
    }

    let backend = feature::resolve_backend();
    log::info!("backend: {backend:?}");

    let dist = resolve::resolve(backend)
        .map_err(|err| format!("could not resolve prebuilt binary: {err}"))?;
    log::info!("resolved dist entry: {} ({})", dist.url, dist.sha256);

    let cache_root = cache_root()?;
    let cache_path = cache_root.join(dist.cache_filename());
    if !cache_path.exists() {
        fetch::download(&dist.url, &cache_path).map_err(|err| format!("download failed: {err}"))?;
    }

    verify::sha256(&cache_path, &dist.sha256)
        .map_err(|err| format!("checksum verification failed: {err}"))?;

    let out_dir = env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    let install_dir = PathBuf::from(out_dir).join("prebuilt");
    extract::tar_zst(&cache_path, &install_dir)
        .map_err(|err| format!("archive extraction failed: {err}"))?;

    link::add_search_dir(&install_dir.join("lib"));
    link::link_default("llama");

    Ok(())
}

fn should_skip() -> bool {
    vars::is_truthy_any(vars::SKIP_DOWNLOAD)
}

fn cache_root() -> Result<PathBuf, String> {
    if let Some(custom) = vars::get(vars::PREBUILT_CACHE_DIR) {
        return Ok(PathBuf::from(custom));
    }
    let target_dir = env::var_os("CARGO_TARGET_DIR")
        .or_else(|| env::var_os("OUT_DIR"))
        .ok_or("neither CARGO_TARGET_DIR nor OUT_DIR are set")?;
    let mut path = PathBuf::from(target_dir);
    path.push("llamars-sys-prebuilt-cache");
    if !path.exists() {
        std::fs::create_dir_all(&path)
            .map_err(|err| format!("could not create cache dir: {err}"))?;
    }
    Ok(path)
}

#[allow(
    dead_code,
    reason = "exposed for future helpers to map backend to dist key"
)]
fn dist_for(backend: Backend) -> &'static str {
    backend.feature_set()
}
