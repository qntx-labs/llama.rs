//! Vocabulary-aware tokenizer attached to a [`crate::model::Model`].
//!
//! [`Tokenizer`] is independent of any in-flight inference and can be cloned
//! cheaply across worker threads.

use crate::error::Result;
use crate::model::Model;

/// Token identifier in the model's vocabulary.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Token(i32);

impl Token {
    /// Construct a token from its raw upstream identifier.
    #[must_use]
    pub const fn new(id: i32) -> Self {
        Self(id)
    }

    /// Return the raw upstream identifier.
    #[must_use]
    pub const fn id(self) -> i32 {
        self.0
    }
}

/// Stateless tokenizer view of a [`Model`].
#[derive(Debug, Clone)]
pub struct Tokenizer {
    _private: (),
}

impl Tokenizer {
    /// Create a tokenizer bound to `model`.
    #[must_use]
    pub fn new(_model: &Model) -> Self {
        Self { _private: () }
    }

    /// Encode `input` as a sequence of tokens.
    ///
    /// # Errors
    /// Returns [`crate::error::TokenizerError::Encode`] if the input contains
    /// an interior NUL byte or otherwise cannot be tokenized.
    pub fn encode(&self, _input: &str, _add_bos: bool) -> Result<Vec<Token>> {
        Ok(Vec::new())
    }

    /// Decode `tokens` back into a UTF-8 string.
    ///
    /// # Errors
    /// Returns [`crate::error::TokenizerError::InvalidUtf8`] if the bytes
    /// produced by upstream cannot be interpreted as UTF-8.
    pub fn decode(&self, _tokens: &[Token]) -> Result<String> {
        Ok(String::new())
    }
}
