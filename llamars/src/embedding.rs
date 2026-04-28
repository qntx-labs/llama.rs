//! Embedding extraction APIs.
//!
//! Embedding-only inference shares the [`crate::model::Model`] /
//! [`crate::context::Context`] machinery but commits to a slightly different
//! decode loop. Full implementation lands in M2.

use crate::error::{EmbeddingError, Result};

/// Owned embedding vector.
#[derive(Debug, Clone)]
pub struct Embedding(Vec<f32>);

impl Embedding {
    /// Construct an embedding from raw values.
    #[must_use]
    pub fn from_vec(values: Vec<f32>) -> Self {
        Self(values)
    }

    /// View the embedding as a slice.
    #[must_use]
    pub fn as_slice(&self) -> &[f32] {
        &self.0
    }

    /// Return the embedding's dimensionality.
    #[must_use]
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Return whether the embedding is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// Placeholder hook used to keep [`EmbeddingError`] visible during M1.
///
/// Replaced in M2 by real embedding extraction APIs.
#[doc(hidden)]
pub fn _todo_marker() -> Result<Embedding> {
    Err(EmbeddingError::Unsupported.into())
}
