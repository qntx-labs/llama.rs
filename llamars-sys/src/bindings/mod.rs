//! Per-target bindgen output dispatcher.
//!
//! Each supported target ships its own pre-generated bindings file. CI keeps
//! these in sync after every `llama.cpp` submodule bump; users do not need a
//! local `clang` toolchain.
//!
//! The `regenerate-bindings` feature overrides this dispatcher by inlining the
//! freshly produced bindings emitted by `build/bindgen.rs` into the build's
//! `OUT_DIR` instead.

#![allow(
    non_camel_case_types,
    non_snake_case,
    non_upper_case_globals,
    missing_docs,
    missing_debug_implementations,
    missing_copy_implementations,
    unsafe_code,
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    clippy::missing_safety_doc,
    clippy::undocumented_unsafe_blocks,
    clippy::multiple_unsafe_ops_per_block,
    rustdoc::all,
    rustdoc::broken_intra_doc_links,
    rustdoc::bare_urls,
    rustdoc::invalid_html_tags,
    reason = "bindgen output cannot satisfy our project-wide lints"
)]

#[cfg(feature = "regenerate-bindings")]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

macro_rules! committed_bindings {
    ($($cfg:meta => $module:ident),+ $(,)?) => {
        $(
            #[cfg(all(not(feature = "regenerate-bindings"), $cfg))]
            mod $module;
            #[cfg(all(not(feature = "regenerate-bindings"), $cfg))]
            pub use $module::*;
        )+
    };
}

committed_bindings! {
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc") => x86_64_pc_windows_msvc,
    all(target_os = "windows", target_arch = "aarch64", target_env = "msvc") => aarch64_pc_windows_msvc,
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu") => x86_64_unknown_linux_gnu,
    all(target_os = "linux", target_arch = "aarch64", target_env = "gnu") => aarch64_unknown_linux_gnu,
    all(target_os = "macos", target_arch = "aarch64") => aarch64_apple_darwin,
    all(target_os = "macos", target_arch = "x86_64") => x86_64_apple_darwin,
}
