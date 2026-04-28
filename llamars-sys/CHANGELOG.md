# llamars-sys changelog

The crate version follows the synthetic scheme `0.<llamacpp_tag>.<patch>` and intentionally does **not** follow Semantic Versioning. Each entry below records the upstream `llama.cpp` tag the bindings target.

## [Unreleased]

### Added

- Initial scaffolding: build script with four linking strategies (`download-binaries`, `source-build`, `load-dynamic`, `system`).
- Per-target `bindings/` directory layout managed by CI.
- `dynamic::LlamaLib` runtime loader handle.
- `wrapper.h` consolidating the FFI surface.
