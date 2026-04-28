//! Production-ready, fully safe Rust bindings to
//! [llama.cpp](https://github.com/ggml-org/llama.cpp).
//!
//! `llamars` provides two layers of API on top of [`llamars-sys`]:
//!
//! - **Low-level safe API** (modules [`backend`], [`model`], [`context`],
//!   [`tokenizer`], [`batch`], [`sampler`]) hews close to the upstream C
//!   surface with safety, threading, and lifetime invariants modelled in the
//!   Rust type system.
//! - **High-level builder API** (module [`engine`], available from `v0.3.0`)
//!   wraps the low-level primitives behind an ergonomic facade with iterator-
//!   and stream-based generation.
//!
//! # Quick start
//!
//! ```no_run
//! use llamars::engine::Engine;
//!
//! # fn main() -> llamars::Result<()> {
//! let engine = Engine::builder()
//!     .with_model_path("tinyllama-1.1b-Q4_K_M.gguf")
//!     .build()?;
//!
//! for chunk in engine.generate("The capital of France is")? {
//!     print!("{}", chunk?.text);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! # Versioning
//!
//! `llamars` follows strict [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
//! Breaking changes occur only at minor version bumps before `1.0` and major
//! bumps thereafter. The companion [`llamars-sys`] crate is pinned with `=`
//! requirements and may break between any two versions.

#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]

pub mod backend;
pub mod batch;
pub mod context;
pub mod embedding;
pub mod engine;
pub mod error;
pub mod memory;
pub mod model;
pub mod sampler;
pub mod tokenizer;

pub use crate::error::{Error, Result};

/// Returns the version of the underlying `llama.cpp` distribution that this
/// crate was built against.
#[must_use]
pub const fn upstream_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
