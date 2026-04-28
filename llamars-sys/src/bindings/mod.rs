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
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    reason = "bindgen output cannot satisfy our project-wide lints"
)]

#[cfg(feature = "regenerate-bindings")]
include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "windows",
    target_arch = "x86_64",
    target_env = "msvc"
))]
mod x86_64_pc_windows_msvc;
#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "windows",
    target_arch = "x86_64",
    target_env = "msvc"
))]
pub use x86_64_pc_windows_msvc::*;

#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "windows",
    target_arch = "aarch64",
    target_env = "msvc"
))]
mod aarch64_pc_windows_msvc;
#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "windows",
    target_arch = "aarch64",
    target_env = "msvc"
))]
pub use aarch64_pc_windows_msvc::*;

#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "linux",
    target_arch = "x86_64",
    target_env = "gnu"
))]
mod x86_64_unknown_linux_gnu;
#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "linux",
    target_arch = "x86_64",
    target_env = "gnu"
))]
pub use x86_64_unknown_linux_gnu::*;

#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "linux",
    target_arch = "aarch64",
    target_env = "gnu"
))]
mod aarch64_unknown_linux_gnu;
#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "linux",
    target_arch = "aarch64",
    target_env = "gnu"
))]
pub use aarch64_unknown_linux_gnu::*;

#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "macos",
    target_arch = "aarch64"
))]
mod aarch64_apple_darwin;
#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "macos",
    target_arch = "aarch64"
))]
pub use aarch64_apple_darwin::*;

#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "macos",
    target_arch = "x86_64"
))]
mod x86_64_apple_darwin;
#[cfg(all(
    not(feature = "regenerate-bindings"),
    target_os = "macos",
    target_arch = "x86_64"
))]
pub use x86_64_apple_darwin::*;
