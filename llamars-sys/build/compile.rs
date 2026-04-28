//! Source-build path that drives upstream llama.cpp's CMake toolchain.
//!
//! This is the diagnostic-friendly fallback when prebuilt binaries are
//! unavailable for the target/backend or when bespoke ABI flags are required.
//! For most users, `download-binaries` is faster and avoids any C++ tooling
//! dependency.

use std::path::PathBuf;

use super::feature::{self, Backend};
use super::link;
use super::log;
use super::vars;

const SUBMODULE_RELATIVE: &str = "llama.cpp";
const LLAMA_HEADER: &str = "include/llama.h";

pub fn run() -> Result<(), String> {
    let source_dir = locate_source_dir()?;
    log::info!("source-build using {source_dir:?}");

    let backend = feature::resolve_backend();
    log::info!("backend: {backend:?}");

    let mut config = cmake::Config::new(&source_dir);
    configure_common(&mut config);
    configure_backend(&mut config, backend);

    let dst = config.build();

    link::add_search_dir(&dst.join("lib"));
    link::add_search_dir(&dst.join("build"));
    link::link_default("llama");

    Ok(())
}

fn locate_source_dir() -> Result<PathBuf, String> {
    if let Some(custom) = vars::get(vars::SOURCE_DIR) {
        return Ok(PathBuf::from(custom));
    }

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .map_err(|_| "CARGO_MANIFEST_DIR is not set".to_owned())?;
    let candidate = PathBuf::from(manifest_dir).join(SUBMODULE_RELATIVE);
    if !candidate.join(LLAMA_HEADER).exists() {
        return Err(format!(
            "llama.cpp submodule is missing at `{}`. Run `git submodule update --init --recursive` or set `{}`.",
            candidate.display(),
            vars::SOURCE_DIR,
        ));
    }
    Ok(candidate)
}

fn configure_common(config: &mut cmake::Config) {
    config
        .define("BUILD_SHARED_LIBS", "OFF")
        .define("LLAMA_BUILD_COMMON", "ON")
        .define("LLAMA_BUILD_EXAMPLES", "OFF")
        .define("LLAMA_BUILD_SERVER", "OFF")
        .define("LLAMA_BUILD_TESTS", "OFF")
        .define("LLAMA_BUILD_TOOLS", "OFF")
        .define("LLAMA_CURL", "OFF");
}

fn configure_backend(config: &mut cmake::Config, backend: Backend) {
    match backend {
        Backend::Cpu => {}
        Backend::Cuda12 | Backend::Cuda13 => {
            config.define("GGML_CUDA", "ON");
        }
        Backend::Vulkan => {
            config.define("GGML_VULKAN", "ON");
        }
        Backend::Metal => {
            config.define("GGML_METAL", "ON");
        }
        Backend::Rocm => {
            config.define("GGML_HIPBLAS", "ON");
        }
    }
}
