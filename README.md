# llama.rs

[![CI](https://github.com/qntx-labs/llama.rs/actions/workflows/ci.yml/badge.svg)](https://github.com/qntx-labs/llama.rs/actions/workflows/ci.yml)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](#license)

Production-ready Rust bindings for [llama.cpp](https://github.com/ggml-org/llama.cpp), with prebuilt binaries, runtime backend switching, and a fully safe high-level API.

## Workspace

This repository hosts two crates:

| Crate | Version | Description |
| --- | --- | --- |
| [`llamars`](./llamars) | `=0.1.0` | Safe high-level API. `#![forbid(unsafe_code)]`. Strict SemVer. |
| [`llamars-sys`](./llamars-sys) | `=0.1.0` | Raw FFI layer. Manages linking, downloads, and bindings generation. |

## Quick start

```toml
[dependencies]
llamars = "0.1"
```

Default features download a prebuilt llama.cpp binary that matches your target and selected backend; **no C/C++ toolchain or `clang` is required for the common case**.

```rust
use llamars::engine::Engine;

let engine = Engine::builder()
    .with_model_path("tinyllama-1.1b-Q4_K_M.gguf")
    .build()?;

for chunk in engine.generate("The capital of France is")? {
    print!("{}", chunk?.text);
}
```

## Linking strategies

`llamars-sys` exposes four mutually exclusive linking modes, controlled by Cargo features:

| Feature | When to use |
| --- | --- |
| `download-binaries` (default) | Production deployments and CI; zero toolchain requirement |
| `source-build` | Custom ABI flags, unreleased upstream commits |
| `load-dynamic` | Runtime backend switching, coexistence with `whisper.cpp` |
| `system` | System package managers, vendored prebuilts |

See [`llamars-sys/README.md`](./llamars-sys/README.md) for full details.

## Backend matrix

| Target | CPU | CUDA 12 | CUDA 13 | Vulkan | Metal |
| --- | :-: | :-: | :-: | :-: | :-: |
| `x86_64-pc-windows-msvc` | ✓ | ✓ | ✓ | ✓ | — |
| `x86_64-unknown-linux-gnu` | ✓ | ✓ | ✓ | ✓ | — |
| `aarch64-unknown-linux-gnu` | ✓ | — | — | ✓ | — |
| `aarch64-pc-windows-msvc` | ✓ | — | — | — | — |
| `aarch64-apple-darwin` | ✓ | — | — | — | ✓ |
| `x86_64-apple-darwin` | ✓ | — | — | — | — |

## Development

```bash
git clone --recursive https://github.com/qntx-labs/llama.rs.git
cd llama.rs
cargo build --workspace
cargo test --workspace
```

## Versioning policy

- `llamars` follows strict [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
- `llamars-sys` uses a synthetic scheme of `0.<llamacpp_tag>.<patch>`. Pin it with `=` requirements; expect breaking changes between any two versions.

## License

Dual-licensed under either of:

- [Apache License 2.0](./LICENSE-APACHE)
- [MIT License](./LICENSE-MIT)

at your option.
