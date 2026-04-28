//! Build orchestrator for `llamars-sys`.
//!
//! Selects exactly one linking strategy based on Cargo features and dispatches
//! to the corresponding sub-module. Feature combinations are validated up front
//! so misconfigurations fail with a clear diagnostic rather than a confusing
//! linker error.

#![allow(
    unreachable_pub,
    dead_code,
    unused_macros,
    missing_docs,
    clippy::shadow_unrelated,
    clippy::indexing_slicing,
    clippy::collapsible_if,
    clippy::exit,
    clippy::disallowed_methods,
    clippy::enum_variant_names,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "Build script is internal; relaxed lints are appropriate"
)]

mod feature;
mod link;
mod log;
mod target;
mod vars;

#[cfg(feature = "download-binaries")]
mod download;

#[cfg(feature = "source-build")]
mod compile;

#[cfg(feature = "system")]
mod system;

#[cfg(feature = "regenerate-bindings")]
mod bindgen;

pub fn run() {
    if let Err(err) = try_run() {
        log::error!("{err}");
        std::process::exit(1);
    }
}

fn try_run() -> Result<(), String> {
    feature::declare_rerun_triggers();

    let strategy = feature::resolve_linking_strategy()?;
    log::info!("linking strategy: {strategy:?}");

    match strategy {
        feature::Linking::DownloadBinaries => dispatch_download_binaries()?,
        feature::Linking::SourceBuild => dispatch_source_build()?,
        feature::Linking::LoadDynamic => dispatch_load_dynamic()?,
        feature::Linking::System => dispatch_system()?,
        feature::Linking::Disabled => log::info!("linking is disabled (`disable-linking` feature)"),
    }

    dispatch_bindgen()?;
    Ok(())
}

#[cfg(feature = "regenerate-bindings")]
fn dispatch_bindgen() -> Result<(), String> {
    let manifest_dir = std::path::PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR").map_err(|_| "CARGO_MANIFEST_DIR is not set")?,
    );
    let inputs = bindgen::Inputs::from_submodule(&manifest_dir)?;
    bindgen::regenerate(&inputs).map(|_| ())
}

#[cfg(not(feature = "regenerate-bindings"))]
fn dispatch_bindgen() -> Result<(), String> {
    Ok(())
}

#[cfg(feature = "download-binaries")]
fn dispatch_download_binaries() -> Result<(), String> {
    download::run()
}

#[cfg(not(feature = "download-binaries"))]
fn dispatch_download_binaries() -> Result<(), String> {
    Err("`download-binaries` feature is not enabled".to_owned())
}

#[cfg(feature = "source-build")]
fn dispatch_source_build() -> Result<(), String> {
    compile::run()
}

#[cfg(not(feature = "source-build"))]
fn dispatch_source_build() -> Result<(), String> {
    Err("`source-build` feature is not enabled".to_owned())
}

fn dispatch_load_dynamic() -> Result<(), String> {
    log::info!("`load-dynamic` selected; emitting no link directives");
    Ok(())
}

#[cfg(feature = "system")]
fn dispatch_system() -> Result<(), String> {
    system::run()
}

#[cfg(not(feature = "system"))]
fn dispatch_system() -> Result<(), String> {
    Err("`system` feature is not enabled".to_owned())
}
