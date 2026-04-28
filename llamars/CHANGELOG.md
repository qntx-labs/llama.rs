# llamars changelog

All notable changes to the `llamars` crate are documented in this file. The crate adheres to [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and strict [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial scaffolding of the safe-API surface: `backend`, `model`, `context`, `tokenizer`, `batch`, `sampler`, `embedding`, `memory`, `engine`.
- Top-level [`Error`] type aggregating sub-module-specific failures with `#[from]` conversions.
- `#![forbid(unsafe_code)]` invariant for the entire crate.

[Unreleased]: https://github.com/qntx-labs/llama.rs/compare/HEAD...HEAD
[`Error`]: https://docs.rs/llamars/latest/llamars/enum.Error.html
