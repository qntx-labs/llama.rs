//! Centralised registry of every environment variable the build script reads.
//!
//! Listing them here keeps the `cargo:rerun-if-env-changed` directives in sync
//! with the variables actually consulted, avoiding silent staleness when an
//! environment-driven option is added or renamed.

#![allow(dead_code, reason = "populated incrementally during M1")]

pub const VERBOSE: &str = "LLAMARS_SYS_VERBOSE";

pub const REGENERATE_BINDINGS: &str = "LLAMARS_REGENERATE_BINDINGS";

pub const SKIP_DOWNLOAD: &[&str] = &[
    "CARGO_NET_OFFLINE",
    "LLAMARS_SKIP_DOWNLOAD",
    "LLAMARS_OFFLINE",
];

pub const PREBUILT_CACHE_DIR: &str = "LLAMARS_PREBUILT_CACHE_DIR";

pub const PREBUILT_OVERRIDE_URL: &str = "LLAMARS_PREBUILT_URL";

pub const SYSTEM_LIB_PATH: &[&str] = &["LLAMARS_LIB_PATH", "LLAMA_LIB_DIR"];
pub const SYSTEM_INCLUDE_PATH: &[&str] = &["LLAMARS_INCLUDE_PATH", "LLAMA_INCLUDE_DIR"];
pub const SYSTEM_PROFILE: &str = "LLAMARS_LIB_PROFILE";

pub const CXX_STDLIB: &[&str] = &["LLAMARS_CXX_STDLIB", "CXXSTDLIB"];

pub const CUDA_VERSION: &str = "LLAMARS_CUDA_VERSION";
pub const CUDA_HOME: &str = "CUDA_HOME";
pub const CUDA_PATH: &str = "CUDA_PATH";

pub const SOURCE_DIR: &str = "LLAMARS_SOURCE_DIR";

pub fn get(var: &str) -> Option<String> {
    println!("cargo:rerun-if-env-changed={var}");
    std::env::var(var).ok()
}

pub fn get_any(vars: &[&str]) -> Option<String> {
    for var in vars {
        if let Some(value) = get(var) {
            return Some(value);
        }
    }
    None
}

pub fn is_truthy(var: &str) -> bool {
    matches!(
        get(var).as_deref(),
        Some("1" | "true" | "TRUE" | "True" | "yes" | "YES" | "on" | "ON")
    )
}

pub fn is_truthy_any(vars: &[&str]) -> bool {
    vars.iter().any(|v| is_truthy(v))
}
