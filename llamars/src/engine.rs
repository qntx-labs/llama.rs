//! High-level builder API on top of the low-level safe layer.
//!
//! [`Engine`] composes a [`crate::model::Model`], [`crate::context::Context`],
//! and [`crate::sampler::Sampler`] behind a fluent builder that targets the
//! 80% case (single model, single user prompt) without forcing users to wire
//! up the lower layers themselves.
//!
//! Iterator-based generation is always available; [`futures_core::Stream`]
//! adaptation is gated behind the `stream` feature. Both are scaffolded here
//! and finished in M3.

use std::path::PathBuf;

use crate::error::{EngineError, Result};
use crate::model::Model;

/// Top-level inference engine.
#[derive(Debug)]
pub struct Engine {
    _model: Model,
}

/// Fluent builder for [`Engine`].
#[derive(Debug, Default)]
pub struct EngineBuilder {
    model_path: Option<PathBuf>,
}

impl Engine {
    /// Begin constructing a new engine.
    #[must_use]
    pub fn builder() -> EngineBuilder {
        EngineBuilder::default()
    }

    /// Generate tokens from `prompt` using the engine's default sampler.
    ///
    /// # Errors
    /// Propagates errors from the underlying model and context layers.
    pub fn generate(&self, _prompt: impl Into<String>) -> Result<GenerateIterator> {
        Ok(GenerateIterator { _private: () })
    }
}

impl EngineBuilder {
    /// Specify the GGUF file to load.
    #[must_use]
    pub fn with_model_path(mut self, path: impl Into<PathBuf>) -> Self {
        self.model_path = Some(path.into());
        self
    }

    /// Finalise the builder and load the model.
    ///
    /// # Errors
    /// Returns [`EngineError::BuilderMissing`] when required fields have not
    /// been set, or propagates underlying load errors.
    pub fn build(self) -> Result<Engine> {
        let path = self.model_path.ok_or(EngineError::BuilderMissing {
            field: "model_path",
        })?;
        let model = Model::load(path)?;
        Ok(Engine { _model: model })
    }
}

/// Iterator-based generation stream produced by [`Engine::generate`].
#[derive(Debug)]
pub struct GenerateIterator {
    _private: (),
}

/// One token chunk emitted by [`GenerateIterator`].
#[derive(Debug, Clone)]
pub struct TokenChunk {
    /// Decoded UTF-8 text for this chunk (may be empty for byte-level tokens).
    pub text: String,
}

impl Iterator for GenerateIterator {
    type Item = Result<TokenChunk>;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}
