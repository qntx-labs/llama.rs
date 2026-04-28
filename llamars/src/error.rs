//! Error type and `Result` alias for the entire `llamars` crate.
//!
//! Sub-module errors compose into the top-level [`enum@Error`] through
//! `#[from]` conversions, so callers can match exhaustively at any boundary
//! while keeping return types short.

use thiserror::Error;

/// Top-level error returned by every fallible `llamars` API.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Backend initialisation failed.
    #[error("backend initialisation failed: {0}")]
    Backend(#[from] BackendError),

    /// Model loading or interrogation failed.
    #[error(transparent)]
    Model(#[from] ModelError),

    /// Context creation, decode, or state management failed.
    #[error(transparent)]
    Context(#[from] ContextError),

    /// Tokenization or detokenization failed.
    #[error(transparent)]
    Tokenizer(#[from] TokenizerError),

    /// Batch construction or capacity overflow.
    #[error(transparent)]
    Batch(#[from] BatchError),

    /// Sampling chain configuration or execution failed.
    #[error(transparent)]
    Sampler(#[from] SamplerError),

    /// Embedding generation failed.
    #[error(transparent)]
    Embedding(#[from] EmbeddingError),

    /// High-level engine error.
    #[error(transparent)]
    Engine(#[from] EngineError),

    /// Runtime dynamic loader error (only applicable with the `load-dynamic`
    /// feature).
    #[cfg(feature = "load-dynamic")]
    #[error("dynamic library error: {0}")]
    DynamicLib(#[from] llamars_sys::dynamic::OpenError),
}

/// Convenience alias.
pub type Result<T, E = Error> = core::result::Result<T, E>;

/// Errors raised when initialising or shutting down the global backend.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BackendError {
    /// The backend reported an internal failure during initialisation.
    #[error("llama.cpp backend initialisation reported failure")]
    InitializationFailed,
}

/// Errors raised while loading or interrogating a model file.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ModelError {
    /// The model file could not be opened, read, or parsed.
    #[error("failed to load model from `{path}`")]
    Load {
        /// Filesystem path that was attempted.
        path: String,
    },

    /// A path passed to the loader was not valid UTF-8.
    #[error("model path is not valid UTF-8")]
    InvalidPath,

    /// A path passed to the loader contained an interior NUL byte.
    #[error("model path contains an interior NUL byte")]
    PathContainsNul,
}

/// Errors raised by [`crate::context::Context`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum ContextError {
    /// Context creation failed.
    #[error("failed to create context")]
    Create,

    /// `llama_decode` returned a non-zero status.
    #[error("decode failed with status {status}")]
    Decode {
        /// Raw status returned by `llama_decode`.
        status: i32,
    },

    /// `llama_encode` returned a non-zero status.
    #[error("encode failed with status {status}")]
    Encode {
        /// Raw status returned by `llama_encode`.
        status: i32,
    },

    /// State save or load failed.
    #[error("context state I/O failed: {reason}")]
    State {
        /// Human-readable cause.
        reason: String,
    },
}

/// Errors raised by [`crate::tokenizer::Tokenizer`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum TokenizerError {
    /// Input could not be tokenized (typically due to an interior NUL byte).
    #[error("tokenization failed: {reason}")]
    Encode {
        /// Human-readable cause.
        reason: String,
    },

    /// Detokenization produced bytes that are not valid UTF-8.
    #[error("detokenized output is not valid UTF-8")]
    InvalidUtf8,
}

/// Errors raised by [`crate::batch::Batch`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum BatchError {
    /// Adding another token would exceed the configured batch capacity.
    #[error("batch capacity exceeded: capacity {capacity}, attempted to insert at {requested}")]
    Overflow {
        /// Maximum batch capacity.
        capacity: usize,
        /// Logical position that triggered the overflow.
        requested: usize,
    },
}

/// Errors raised by [`crate::sampler::Sampler`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum SamplerError {
    /// The configured grammar string is invalid.
    #[error("invalid grammar: {reason}")]
    InvalidGrammar {
        /// Human-readable cause.
        reason: String,
    },
}

/// Errors raised by [`crate::embedding`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EmbeddingError {
    /// The model does not advertise an embedding output.
    #[error("model does not produce embeddings")]
    Unsupported,
}

/// Errors raised by the high-level [`crate::engine::Engine`].
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum EngineError {
    /// The engine builder is missing a required field.
    #[error("engine builder is missing required field `{field}`")]
    BuilderMissing {
        /// Name of the field that was not set.
        field: &'static str,
    },
}
