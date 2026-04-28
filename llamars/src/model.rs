//! GGUF model handle and parameter builder.
//!
//! [`Model`] is a cheap-to-clone `Arc` wrapper around the underlying
//! `llama_model` pointer; multiple worker threads can share a single weight
//! load by cloning the handle. The actual implementation lands in M2.

use std::path::Path;

use crate::error::{ModelError, Result};

/// Shared, thread-safe handle to a loaded `llama.cpp` model.
#[derive(Debug, Clone)]
pub struct Model {
    _private: (),
}

/// Builder for [`Model`] load parameters.
#[derive(Debug, Default, Clone)]
pub struct ModelParams {
    _private: (),
}

impl ModelParams {
    /// Create a new builder seeded with upstream defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Model {
    /// Load a model from `path` using the default parameters.
    ///
    /// # Errors
    /// Returns [`ModelError::Load`] when the file cannot be opened or parsed.
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        Self::load_with(path, ModelParams::default())
    }

    /// Load a model from `path` with explicit parameters.
    ///
    /// # Errors
    /// Returns [`ModelError::Load`] when the file cannot be opened or parsed,
    /// or [`ModelError::InvalidPath`] when the path cannot be encoded in the
    /// host's filesystem encoding.
    pub fn load_with(path: impl AsRef<Path>, _params: ModelParams) -> Result<Self> {
        let _ = path.as_ref();
        Err(ModelError::Load {
            path: String::new(),
        }
        .into())
    }
}
