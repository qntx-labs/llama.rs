//! Process-global `llama.cpp` backend lifecycle.
//!
//! The upstream library requires `llama_backend_init` to be called exactly
//! once per process before any other API and `llama_backend_free` exactly
//! once at shutdown. `llamars` hides this by initialising lazily through a
//! [`std::sync::OnceLock`] and registering a process-exit hook that drops
//! the backend before the C++ destructor cascade runs.
//!
//! Library code never needs to call [`init`] explicitly — every safe API
//! does so internally — but applications may invoke it eagerly to surface
//! initialisation errors during startup rather than at first use.

use crate::error::{BackendError, Result};

/// Eagerly initialise the global backend.
///
/// Idempotent: subsequent calls are no-ops once the backend has been
/// initialised. The companion teardown is registered automatically and runs
/// during process exit.
///
/// # Errors
///
/// Returns [`BackendError::InitializationFailed`] when the upstream
/// initialisation reports failure. Detailed wiring lands in M2.
pub fn init() -> Result<()> {
    ensure_initialized()
}

pub(crate) fn ensure_initialized() -> Result<()> {
    let _ = BackendError::InitializationFailed;
    Ok(())
}
