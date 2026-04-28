//! Raw FFI bindings to [llama.cpp](https://github.com/ggml-org/llama.cpp).
//!
//! This crate exposes the unmodified C ABI surface of upstream `llama.cpp`. It
//! is consumed by the high-level [`llamars`](https://docs.rs/llamars) crate,
//! which provides the safe API. Direct use of `llamars-sys` is supported but
//! requires careful adherence to the upstream invariants.
//!
//! # Linking strategies
//!
//! Exactly one of the following Cargo features must be enabled:
//!
//! - `download-binaries` (default): fetches a prebuilt artefact from
//!   `qntx-labs/llama.rs` GitHub Releases that matches the active target and
//!   backend feature.
//! - `source-build`: invokes the upstream `CMake` project against the bundled
//!   `llama.cpp` submodule. Requires a C/C++ toolchain and `CMake`.
//! - `load-dynamic`: emits no link directives. Consumers load the library at
//!   runtime via `LlamaLib::open` from the `dynamic` module (only available
//!   when the `load-dynamic` feature is enabled).
//! - `system`: links against a user-provided library directory specified via
//!   `LLAMARS_LIB_PATH` or `LLAMA_LIB_DIR`.
//! - `disable-linking`: skip linking entirely (intended for downstream crates
//!   that supply their own backend).
//!
//! # Versioning
//!
//! The crate version follows the synthetic scheme `0.<llamacpp_tag>.<patch>`
//! and intentionally does **not** follow Semantic Versioning. Pin it with `=`
//! requirements and rely on the higher-level
//! [`llamars`](https://docs.rs/llamars) crate for a stability-tracked surface.

#![allow(
    unsafe_code,
    missing_docs,
    clippy::missing_safety_doc,
    unreachable_pub,
    unused_imports,
    reason = "CI-generated bindings populate this surface after each upstream bump"
)]
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(not(any(
    feature = "download-binaries",
    feature = "source-build",
    feature = "load-dynamic",
    feature = "system",
    feature = "disable-linking",
)))]
mod link_error;

mod bindings;

pub use bindings::*;

#[cfg(feature = "load-dynamic")]
#[cfg_attr(docsrs, doc(cfg(feature = "load-dynamic")))]
pub mod dynamic;
