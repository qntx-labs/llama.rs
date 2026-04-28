//! Token batch builder consumed by `Context::decode` (see [`crate::context`]).

use crate::error::{BatchError, Result};
use crate::tokenizer::Token;

/// Mutable, reusable batch of tokens scheduled for a single decode call.
#[derive(Debug)]
pub struct Batch {
    capacity: usize,
    tokens: Vec<Token>,
}

impl Batch {
    /// Allocate a new batch with `capacity` token slots.
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            capacity,
            tokens: Vec::with_capacity(capacity),
        }
    }

    /// Append a single token to the batch.
    ///
    /// # Errors
    /// Returns [`BatchError::Overflow`] when the batch already contains
    /// `capacity` tokens.
    pub fn push(&mut self, token: Token) -> Result<()> {
        if self.tokens.len() >= self.capacity {
            return Err(BatchError::Overflow {
                capacity: self.capacity,
                requested: self.tokens.len(),
            }
            .into());
        }
        self.tokens.push(token);
        Ok(())
    }

    /// Return the number of tokens currently buffered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tokens.len()
    }

    /// Return whether the batch is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tokens.is_empty()
    }

    /// Return the configured maximum capacity.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Reset the batch so it can be reused without reallocating.
    pub fn clear(&mut self) {
        self.tokens.clear();
    }
}
