//! Inference context bound to a [`crate::model::Model`].
//!
//! [`Context`] owns the per-session `llama_context` along with its KV cache
//! and serves as the entry point for [`crate::batch::Batch`]-driven decode.
//! Full implementation lands in M2.

use crate::error::{ContextError, Result};
use crate::model::Model;

/// Inference context.
///
/// Cheap to construct relative to [`Model`], but heavy enough that production
/// servers typically reuse a [`Context`] across requests.
#[derive(Debug)]
pub struct Context {
    _private: (),
}

/// Builder for context parameters.
#[derive(Debug, Default, Clone)]
pub struct ContextParams {
    _private: (),
}

impl ContextParams {
    /// Create a new builder seeded with upstream defaults.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Context {
    /// Create a new context bound to `model` with default parameters.
    ///
    /// # Errors
    /// Returns [`ContextError::Create`] when the upstream allocator fails.
    pub fn new(model: &Model) -> Result<Self> {
        Self::new_with(model, ContextParams::default())
    }

    /// Create a new context bound to `model` with explicit parameters.
    ///
    /// # Errors
    /// Returns [`ContextError::Create`] when the upstream allocator fails.
    pub fn new_with(_model: &Model, _params: ContextParams) -> Result<Self> {
        Err(ContextError::Create.into())
    }
}
