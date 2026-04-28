//! Bindgen invocation for the optional `regenerate-bindings` feature.
//!
//! This path is gated because most users should rely on the pre-generated
//! bindings committed under `src/bindings/<target>.rs`. Regenerating requires
//! a working `clang` toolchain and the `llama.cpp` submodule to be checked
//! out so that `wrapper.h` can `#include "llama.h"`.

use std::env;
use std::path::PathBuf;

use super::log;
use super::vars;

const HEADER: &str = "wrapper.h";
const SUBMODULE_INCLUDE: &str = "llama.cpp/include";

pub fn regenerate() -> Result<(), String> {
    if !vars::is_truthy(vars::REGENERATE_BINDINGS) && !explicit_feature_enabled() {
        return Ok(());
    }

    let manifest_dir =
        env::var("CARGO_MANIFEST_DIR").map_err(|_| "CARGO_MANIFEST_DIR is not set".to_owned())?;
    let manifest_dir = PathBuf::from(manifest_dir);
    let header = manifest_dir.join(HEADER);
    let include = manifest_dir.join(SUBMODULE_INCLUDE);

    if !header.exists() {
        return Err(format!("`{}` is missing", header.display()));
    }
    if !include.exists() {
        return Err(format!(
            "`{}` is missing; ensure the submodule is checked out",
            include.display()
        ));
    }

    let target_triple = env::var("TARGET").unwrap_or_default();
    let out_dir = env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    let out_path = PathBuf::from(out_dir).join("bindings.rs");
    log::info!(
        "regenerating bindings for `{target_triple}` into `{}`",
        out_path.display()
    );

    let bindings = bindgen::Builder::default()
        .header(header.to_string_lossy())
        .clang_arg(format!("-I{}", include.display()))
        .use_core()
        .layout_tests(false)
        .derive_default(true)
        .derive_eq(true)
        .derive_hash(true)
        .derive_partialeq(true)
        .allowlist_function("llama_.*")
        .allowlist_function("ggml_.*")
        .allowlist_function("gguf_.*")
        .allowlist_type("llama_.*")
        .allowlist_type("ggml_.*")
        .allowlist_type("gguf_.*")
        .allowlist_var("LLAMA_.*")
        .allowlist_var("GGML_.*")
        .allowlist_var("GGUF_.*")
        .prepend_enum_name(false)
        .generate()
        .map_err(|err| format!("bindgen failed: {err}"))?;

    bindings
        .write_to_file(&out_path)
        .map_err(|err| format!("could not write bindings: {err}"))?;
    println!(
        "cargo:rustc-env=LLAMARS_SYS_REGENERATED_BINDINGS={}",
        out_path.display()
    );
    Ok(())
}

fn explicit_feature_enabled() -> bool {
    env::var_os("CARGO_FEATURE_REGENERATE_BINDINGS").is_some()
}
