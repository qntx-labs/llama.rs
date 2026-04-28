//! System-installed library discovery via environment variables.
//!
//! Users opting into the `system` feature take responsibility for ensuring
//! the resulting library is ABI-compatible with the bindings shipped by this
//! crate. The build script merely emits link directives based on the path
//! pointed to by `LLAMARS_LIB_PATH` (or `LLAMA_LIB_DIR`) and the optional
//! `LLAMARS_INCLUDE_PATH`.

use std::path::PathBuf;

use super::link::LinkPlan;
use super::log;
use super::target::Target;
use super::vars;

pub fn run() -> Result<(), String> {
    let lib_dir = vars::get_any(vars::SYSTEM_LIB_PATH).ok_or_else(|| {
        format!(
            "set one of {:?} to use the `system` feature",
            vars::SYSTEM_LIB_PATH
        )
    })?;
    let lib_dir = PathBuf::from(lib_dir);
    if !lib_dir.is_dir() {
        return Err(format!("`{}` is not a directory", lib_dir.display()));
    }
    log::info!("system library directory: {}", lib_dir.display());

    let target = Target::from_cargo_env();
    let mut plan = LinkPlan::new();
    plan.search_dir(&lib_dir)
        .default_lib("llama")
        .cxx_stdlib(&target);
    plan.emit();
    Ok(())
}
