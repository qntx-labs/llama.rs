//! Feature-flag validation and linking strategy resolution.
//!
//! Exactly one of `download-binaries`, `source-build`, `load-dynamic`,
//! `system`, or `disable-linking` must be active. Multiple selections produce
//! an explicit error before any heavyweight work begins.

use super::vars;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Linking {
    DownloadBinaries,
    SourceBuild,
    LoadDynamic,
    System,
    Disabled,
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Backend {
    Cpu,
    Cuda12,
    Cuda13,
    Vulkan,
    Metal,
    Rocm,
}

const ALL_LINKING: &[(Linking, &str)] = &[
    (Linking::DownloadBinaries, "download-binaries"),
    (Linking::SourceBuild, "source-build"),
    (Linking::LoadDynamic, "load-dynamic"),
    (Linking::System, "system"),
    (Linking::Disabled, "disable-linking"),
];

const ALL_BACKENDS: &[(Backend, &str)] = &[
    (Backend::Cuda13, "cuda13"),
    (Backend::Cuda12, "cuda12"),
    (Backend::Vulkan, "vulkan"),
    (Backend::Metal, "metal"),
    (Backend::Rocm, "rocm"),
    (Backend::Cpu, "cpu"),
];

pub fn declare_rerun_triggers() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build");
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=src/bindings");

    for (_, name) in ALL_LINKING {
        println!(
            "cargo:rerun-if-env-changed=CARGO_FEATURE_{}",
            to_upper(name)
        );
    }
    for (_, name) in ALL_BACKENDS {
        println!(
            "cargo:rerun-if-env-changed=CARGO_FEATURE_{}",
            to_upper(name)
        );
    }
}

pub fn resolve_linking_strategy() -> Result<Linking, String> {
    let enabled: Vec<Linking> = ALL_LINKING
        .iter()
        .filter(|(_, name)| has_feature(name))
        .map(|(strategy, _)| *strategy)
        .collect();

    match enabled.as_slice() {
        [] => Err(format!(
            "no linking strategy is enabled; enable exactly one of: {}",
            join_features(ALL_LINKING)
        )),
        [single] => Ok(*single),
        many => Err(format!(
            "multiple linking strategies are enabled: {:?}; enable exactly one of: {}",
            many,
            join_features(ALL_LINKING)
        )),
    }
}

#[allow(dead_code, reason = "populated incrementally during M1")]
pub fn resolve_backend() -> Backend {
    for (backend, name) in ALL_BACKENDS {
        if has_feature(name) {
            return *backend;
        }
    }
    Backend::Cpu
}

#[allow(dead_code, reason = "populated incrementally during M1")]
pub fn cuda_version_override() -> Option<&'static str> {
    match vars::get(vars::CUDA_VERSION).as_deref() {
        Some("12") => Some("cu12"),
        Some("13") => Some("cu13"),
        _ => None,
    }
}

fn has_feature(name: &str) -> bool {
    std::env::var(format!("CARGO_FEATURE_{}", to_upper(name))).is_ok()
}

fn to_upper(name: &str) -> String {
    name.to_uppercase().replace('-', "_")
}

fn join_features(table: &[(Linking, &str)]) -> String {
    table
        .iter()
        .map(|(_, n)| format!("`{n}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

impl Backend {
    pub fn feature_set(self) -> &'static str {
        match self {
            Self::Cpu => "none",
            Self::Cuda12 => "cu12",
            Self::Cuda13 => "cu13",
            Self::Vulkan => "vulkan",
            Self::Metal => "metal",
            Self::Rocm => "rocm",
        }
    }
}
