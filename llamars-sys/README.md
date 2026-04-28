# llamars-sys

Raw FFI bindings to [llama.cpp](https://github.com/ggml-org/llama.cpp), with a build script that supports four mutually exclusive linking strategies.

This crate is the FFI substrate for [`llamars`](https://docs.rs/llamars). Direct use is supported but requires careful adherence to upstream invariants; most users should depend on `llamars` instead.

## Linking strategies

Exactly one of these features must be enabled:

| Feature | Default | Behaviour |
| --- | :-: | --- |
| `download-binaries` | ✓ | Fetch a prebuilt artefact from `qntx-labs/llama.rs` GitHub Releases that matches the active target and backend. Zero toolchain requirement. |
| `source-build` | | Invoke CMake on the bundled `llama.cpp` submodule. Requires CMake plus a working C/C++ toolchain. |
| `load-dynamic` | | Emit no link directives. Consumers load the shared library at runtime via [`dynamic::LlamaLib::open`]. |
| `system` | | Use a user-provided library directory specified by `LLAMARS_LIB_PATH` or `LLAMA_LIB_DIR`. |
| `disable-linking` | | Skip linking entirely (intended for downstream crates that supply their own backend). |

## Backend features

`download-binaries` and `source-build` honour the following backend selection:

| Feature | Hardware target |
| --- | --- |
| `cpu` | CPU-only (default fallback) |
| `cuda12` | NVIDIA CUDA 12.x |
| `cuda13` | NVIDIA CUDA 13.x |
| `vulkan` | Vulkan (vendor-agnostic GPU) |
| `metal` | Apple Metal (macOS, iOS) |
| `rocm` | AMD ROCm |

## Environment variables

| Variable | Purpose |
| --- | --- |
| `LLAMARS_SYS_VERBOSE` | Emit additional diagnostics from the build script. |
| `LLAMARS_OFFLINE` / `CARGO_NET_OFFLINE` | Skip the download step and rely on a cache hit or system library. |
| `LLAMARS_PREBUILT_CACHE_DIR` | Override the on-disk download cache. |
| `LLAMARS_PREBUILT_URL` | Force the download URL (skips checksum verification). |
| `LLAMARS_LIB_PATH` / `LLAMA_LIB_DIR` | Library search directory for the `system` feature. |
| `LLAMARS_INCLUDE_PATH` / `LLAMA_INCLUDE_DIR` | Header search directory. |
| `LLAMARS_SOURCE_DIR` | Override the `llama.cpp` submodule path. |
| `LLAMARS_REGENERATE_BINDINGS` | Regenerate bindings via `bindgen` instead of using the committed snapshot. |
| `LLAMARS_CUDA_VERSION` | Pin CUDA major version (`12` or `13`). |

## Versioning

The crate version follows the synthetic scheme `0.<llamacpp_tag>.<patch>` and intentionally does **not** follow Semantic Versioning. Pin it with `=` requirements (e.g. `llamars-sys = "=0.b9000.0"`) and rely on the higher-level `llamars` crate for stability tracking.

## License

Dual-licensed under [Apache-2.0](../LICENSE-APACHE) or [MIT](../LICENSE-MIT) at your option.
