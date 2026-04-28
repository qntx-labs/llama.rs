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
use std::path::{Path, PathBuf};

use super::feature;
use super::link::LinkPlan;
use super::log;
use super::target::Target;
use super::vars;

pub fn run() -> Result<(), String> {
    if should_skip() {
        log::info!("download skipped via environment variable");
        return Ok(());
    }

    let target = Target::from_cargo_env();
    let backend = feature::resolve_backend();
    log::info!("download target={} backend={backend:?}", target.triple);

    let dist = resolve::resolve(backend)
        .map_err(|err| format!("could not resolve prebuilt binary: {err}"))?;
    log::info!("resolved dist entry: {}", dist.url);

    let cache_path = cache_root()?.join(dist.cache_filename());
    if !cache_path.exists() {
        fetch::download(&dist.url, &cache_path).map_err(|err| format!("download failed: {err}"))?;
    }

    verify::sha256(&cache_path, &dist.sha256)
        .map_err(|err| format!("checksum verification failed: {err}"))?;

    let install_dir = install_root()?;
    extract::tar_zst(&cache_path, &install_dir)
        .map_err(|err| format!("archive extraction failed: {err}"))?;
    let lib_dir = locate_lib_dir(&install_dir)?;

    let mut plan = LinkPlan::new();
    plan.search_dir(&lib_dir)
        .default_lib("llama")
        .cxx_stdlib(&target);
    plan.emit();
    Ok(())
}

fn should_skip() -> bool {
    vars::is_truthy_any(vars::SKIP_DOWNLOAD)
}

fn install_root() -> Result<PathBuf, String> {
    let out_dir = env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    Ok(PathBuf::from(out_dir).join("prebuilt"))
}

fn locate_lib_dir(install_dir: &Path) -> Result<PathBuf, String> {
    for candidate in [install_dir.join("lib"), install_dir.to_path_buf()] {
        if candidate.is_dir() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "extracted archive at `{}` does not contain a `lib/` directory; the dist entry may be malformed",
        install_dir.display()
    ))
}

fn cache_root() -> Result<PathBuf, String> {
    if let Some(custom) = vars::get(vars::PREBUILT_CACHE_DIR) {
        let path = PathBuf::from(custom);
        std::fs::create_dir_all(&path)
            .map_err(|err| format!("could not create cache dir: {err}"))?;
        return Ok(path);
    }
    let target_dir = env::var_os("CARGO_TARGET_DIR")
        .or_else(|| env::var_os("OUT_DIR"))
        .ok_or("neither CARGO_TARGET_DIR nor OUT_DIR are set")?;
    let mut path = PathBuf::from(target_dir);
    path.push("llamars-sys-prebuilt-cache");
    std::fs::create_dir_all(&path).map_err(|err| format!("could not create cache dir: {err}"))?;
    Ok(path)
}
