# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
for the `llamars` crate. The `llamars-sys` crate uses a synthetic version
scheme of `0.<llamacpp_tag>.<patch>` and breaking changes may occur in any
release; pin it with `=` requirements when depending directly.

## [Unreleased]

### Added

- Workspace skeleton with `llamars` and `llamars-sys` crates.
- Submodule wiring for `ggml-org/llama.cpp`.
- Initial CI workflow scaffolding for prebuilt binary distribution.
- `deny.toml` for dependency, license, and source auditing.

[Unreleased]: https://github.com/qntx-labs/llama.rs/compare/HEAD...HEAD
