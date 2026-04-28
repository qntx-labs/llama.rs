//! Composable sampling chain.
//!
//! Mirrors upstream `llama_sampler` semantics: chains are linear pipelines of
//! samplers (temperature, top-k, top-p, mirostat, grammar, ...) terminated by
//! a final selection stage. Full implementation lands in M2.

use crate::error::Result;

/// Owned sampling chain handle.
#[derive(Debug)]
pub struct Sampler {
    _private: (),
}

/// Builder for composing a [`Sampler`] chain.
#[derive(Debug, Default)]
pub struct SamplerBuilder {
    _private: (),
}

impl Sampler {
    /// Start a new builder.
    #[must_use]
    pub fn builder() -> SamplerBuilder {
        SamplerBuilder::default()
    }
}

impl SamplerBuilder {
    /// Finalise the builder and produce a [`Sampler`].
    ///
    /// # Errors
    /// May propagate sampler-specific configuration errors (e.g. invalid
    /// grammar) once the chain types are connected in M2.
    pub fn build(self) -> Result<Sampler> {
        Ok(Sampler { _private: () })
    }
}
