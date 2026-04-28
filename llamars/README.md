# llamars

[![Crates.io](https://img.shields.io/crates/v/llamars.svg)](https://crates.io/crates/llamars)
[![Documentation](https://docs.rs/llamars/badge.svg)](https://docs.rs/llamars)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Production-ready, fully safe Rust bindings to [llama.cpp](https://github.com/ggml-org/llama.cpp). Strict Semantic Versioning, prebuilt binaries by default, and a `#![forbid(unsafe_code)]` API.

## Quick start

```toml
[dependencies]
llamars = "0.1"
```

```rust
use llamars::engine::Engine;

let engine = Engine::builder()
    .with_model_path("tinyllama-1.1b-Q4_K_M.gguf")
    .build()?;

for chunk in engine.generate("The capital of France is")? {
    print!("{}", chunk?.text);
}
```

## Two layers of API

- **Low-level safe API** for maximum control: [`Model`](`crate::model::Model`), [`Context`](`crate::context::Context`), [`Tokenizer`](`crate::tokenizer::Tokenizer`), [`Batch`](`crate::batch::Batch`), [`Sampler`](`crate::sampler::Sampler`). All types are `#![forbid(unsafe_code)]`, lifetime-free, and reference-counted where sharing is sensible.
- **High-level builder API** for the 80% case: `Engine`, `EngineBuilder`, `GenerateIterator`, and (with the `stream` feature) `GenerateStream`.

## Feature flags

| Feature | Description |
| --- | --- |
| `download-binaries` (default) | Download a prebuilt `llama.cpp` artefact for the active target/backend. |
| `source-build` | Build `llama.cpp` from the bundled submodule via CMake. |
| `load-dynamic` | Resolve symbols at runtime via `libloading`. |
| `system` | Link against a user-provided library directory. |
| `cpu` / `cuda12` / `cuda13` / `vulkan` / `metal` / `rocm` | Backend selection. |
| `tls-rustls` (default) / `tls-native` / ... | TLS backend for downloads. |
| `stream` | `futures_core::Stream` adaptation for [`GenerateStream`]. |
| `tracing` | Emit structured spans through the `tracing` ecosystem. |

## License

Dual-licensed under [Apache-2.0](../LICENSE-APACHE) or [MIT](../LICENSE-MIT) at your option.
