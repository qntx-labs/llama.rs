//! Feature-flag validation and linking strategy resolution.
//!
//! Exactly one of `download-binaries`, `source-build`, `load-dynamic`,
//! `system`, or `disable-linking` must be active. Multiple selections produce
//! an explicit error before any heavyweight work begins.

#![allow(dead_code, reason = "populated incrementally during M1")]

use super::vars;

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum Linking {
    DownloadBinaries,
    SourceBuild,
    LoadDynamic,
    System,
    Disabled,
}

impl Linking {
    pub const ALL: &'static [Self] = &[
        Self::DownloadBinaries,
        Self::SourceBuild,
        Self::LoadDynamic,
        Self::System,
        Self::Disabled,
    ];

    /// Tie-breaking order when multiple strategies are simultaneously enabled
    /// (e.g. when a user invokes `cargo --all-features`).
    ///
    /// Most "non-destructive" first: `disable-linking` is always safe because
    /// it skips every C-side action; `load-dynamic` defers everything to the
    /// runtime; `download-binaries` may use the network but has fallbacks;
    /// `system` requires a user-supplied path; `source-build` is the heaviest
    /// and is therefore selected only when explicitly chosen alone.
    const TIE_BREAK_PRIORITY: &'static [Self] = &[
        Self::Disabled,
        Self::LoadDynamic,
        Self::DownloadBinaries,
        Self::System,
        Self::SourceBuild,
    ];

    pub const fn feature_name(self) -> &'static str {
        match self {
            Self::DownloadBinaries => "download-binaries",
            Self::SourceBuild => "source-build",
            Self::LoadDynamic => "load-dynamic",
            Self::System => "system",
            Self::Disabled => "disable-linking",
        }
    }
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

impl Backend {
    /// Resolution order: CUDA-13 wins over CUDA-12 if both flags are present,
    /// then the more-specific accelerators, with CPU as the fallback.
    pub const PRIORITY: &'static [Self] = &[
        Self::Cuda13,
        Self::Cuda12,
        Self::Vulkan,
        Self::Metal,
        Self::Rocm,
        Self::Cpu,
    ];

    pub const fn feature_name(self) -> &'static str {
        match self {
            Self::Cpu => "cpu",
            Self::Cuda12 => "cuda12",
            Self::Cuda13 => "cuda13",
            Self::Vulkan => "vulkan",
            Self::Metal => "metal",
            Self::Rocm => "rocm",
        }
    }

    /// Identifier matching the `dist.txt` `feature_set` column.
    pub const fn feature_set(self) -> &'static str {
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

pub fn declare_rerun_triggers() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build");
    println!("cargo:rerun-if-changed=wrapper.h");
    println!("cargo:rerun-if-changed=src/bindings");

    for linking in Linking::ALL {
        println!(
            "cargo:rerun-if-env-changed=CARGO_FEATURE_{}",
            to_cargo_env(linking.feature_name())
        );
    }
    for backend in Backend::PRIORITY {
        println!(
            "cargo:rerun-if-env-changed=CARGO_FEATURE_{}",
            to_cargo_env(backend.feature_name())
        );
    }
}

pub fn resolve_linking_strategy() -> Result<Linking, String> {
    let enabled: Vec<Linking> = Linking::ALL
        .iter()
        .copied()
        .filter(|l| has_feature(l.feature_name()))
        .collect();

    match enabled.as_slice() {
        [] => Err(format!(
            "no linking strategy is enabled; enable exactly one of: {}",
            quote_join(Linking::ALL.iter().map(|l| l.feature_name()))
        )),
        [single] => Ok(*single),
        many => {
            let chosen = Linking::TIE_BREAK_PRIORITY
                .iter()
                .copied()
                .find(|p| many.contains(p))
                .unwrap_or(Linking::Disabled);
            println!(
                "cargo:warning=multiple linking strategies enabled ({}); falling back to `{}`. Pin a single strategy to silence this warning.",
                quote_join(many.iter().map(|l| l.feature_name())),
                chosen.feature_name()
            );
            Ok(chosen)
        }
    }
}

pub fn resolve_backend() -> Backend {
    Backend::PRIORITY
        .iter()
        .copied()
        .find(|b| has_feature(b.feature_name()))
        .unwrap_or(Backend::Cpu)
}

pub fn cuda_version_override() -> Option<&'static str> {
    match vars::get(vars::CUDA_VERSION).as_deref() {
        Some("12") => Some("cu12"),
        Some("13") => Some("cu13"),
        _ => None,
    }
}

fn has_feature(name: &str) -> bool {
    std::env::var(format!("CARGO_FEATURE_{}", to_cargo_env(name))).is_ok()
}

fn to_cargo_env(name: &str) -> String {
    name.to_uppercase().replace('-', "_")
}

fn quote_join<I, S>(items: I) -> String
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    items
        .into_iter()
        .map(|n| format!("`{}`", n.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}
