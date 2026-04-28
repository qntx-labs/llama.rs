//! End-to-end smoke test for the `llamars` public surface.
//!
//! Exercises only the parts of the API that exist at the M1 milestone: error
//! enums, builders, and value types. Real model loading lands in M2 once the
//! sys layer is fully wired.

#![allow(
    unused_crate_dependencies,
    clippy::tests_outside_test_module,
    clippy::panic,
    clippy::unwrap_used,
    reason = "integration tests live at the top of their own crate by convention"
)]

use llamars::error::{BatchError, EngineError, ModelError, TokenizerError};
use llamars::{batch::Batch, engine::Engine, error::Error, memory::MemoryUsage, tokenizer::Token};

#[test]
fn error_types_are_send_and_sync() {
    fn assert_traits<T: Send + Sync>() {}
    assert_traits::<Error>();
    assert_traits::<ModelError>();
    assert_traits::<TokenizerError>();
    assert_traits::<BatchError>();
    assert_traits::<EngineError>();
}

#[test]
fn batch_overflow_is_reported_with_context() {
    let mut batch = Batch::with_capacity(2);
    assert_eq!(batch.capacity(), 2);
    batch.push(Token::new(1)).unwrap();
    batch.push(Token::new(2)).unwrap();

    let err = batch.push(Token::new(3)).unwrap_err();
    let Error::Batch(BatchError::Overflow {
        capacity,
        requested,
    }) = err
    else {
        panic!("expected Batch overflow");
    };
    assert_eq!(capacity, 2);
    assert_eq!(requested, 2);
}

#[test]
fn engine_builder_requires_model_path() {
    let err = Engine::builder().build().unwrap_err();
    let Error::Engine(EngineError::BuilderMissing { field }) = err else {
        panic!("expected builder validation error");
    };
    assert_eq!(field, "model_path");
}

#[test]
fn token_round_trip() {
    let token = Token::new(42);
    assert_eq!(token.id(), 42);
}

#[test]
fn memory_usage_total_is_sum_of_parts() {
    let usage = MemoryUsage {
        weights: 100,
        kv_cache: 25,
        scratch: 5,
    };
    assert_eq!(usage.total(), 130);
    assert_eq!(
        usage.to_string(),
        "weights=100B, kv_cache=25B, scratch=5B, total=130B"
    );
}
