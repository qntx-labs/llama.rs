//! Runtime loading of `llama.cpp` via `libloading`.
//!
//! Enabled via the `load-dynamic` Cargo feature. This module exposes a
//! `LlamaLib` handle that resolves the symbol table at runtime, allowing a
//! single Rust binary to switch between hardware-accelerated backends without
//! recompilation. The table itself is populated in M1 step 2; until then,
//! [`LlamaLib::open`] returns the underlying `libloading::Library` handle so
//! consumers can begin wiring up runtime selection logic.

use std::fmt;
use std::path::Path;

use libloading::Library;

/// Runtime handle to a dynamically loaded `llama.cpp` library.
#[derive(Debug)]
pub struct LlamaLib {
    handle: Library,
}

/// Errors that can occur while opening a `llama.cpp` dylib at runtime.
#[derive(Debug)]
#[non_exhaustive]
pub enum OpenError {
    /// The dynamic loader rejected the path (file missing, wrong format, or
    /// missing dependency such as `cudart64_12.dll`).
    Load {
        /// Path the loader was asked to open.
        path: String,
        /// Underlying loader error.
        source: libloading::Error,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load { path, source } => write!(f, "could not load `{path}`: {source}"),
        }
    }
}

impl std::error::Error for OpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Load { source, .. } => Some(source),
        }
    }
}

impl LlamaLib {
    /// Load the `llama.cpp` shared library from `path`.
    ///
    /// The exact filename depends on the host: on Windows it is typically
    /// `llama.dll`, on Linux `libllama.so`, and on macOS `libllama.dylib`.
    ///
    /// # Errors
    /// Returns [`OpenError::Load`] if the dynamic loader cannot resolve the
    /// path or one of its transitive dependencies.
    ///
    /// # Safety
    /// The caller must ensure the loaded library is a genuine build of
    /// `llama.cpp` whose ABI matches the bindings shipped by this crate. A
    /// mismatching version will produce undefined behaviour at the first FFI
    /// call.
    pub unsafe fn open(path: impl AsRef<Path>) -> Result<Self, OpenError> {
        let path = path.as_ref();
        let display = path.display().to_string();
        let handle = unsafe { Library::new(path) }.map_err(|err| OpenError::Load {
            path: display,
            source: err,
        })?;
        Ok(Self { handle })
    }

    /// Borrow the underlying `libloading::Library` handle.
    ///
    /// Used by the high-level wrapper to populate its symbol cache. Direct
    /// consumers of `llamars-sys` rarely need this.
    #[must_use]
    pub fn handle(&self) -> &Library {
        &self.handle
    }
}
