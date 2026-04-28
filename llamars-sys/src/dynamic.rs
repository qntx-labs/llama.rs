//! Runtime loading of `llama.cpp` via `libloading`.
//!
//! Enabled via the `load-dynamic` Cargo feature. This module exposes a
//! `LlamaLib` handle that resolves the symbol table at runtime, allowing a
//! single Rust binary to switch between hardware-accelerated backends without
//! recompilation.
//!
//! The full symbol table is populated as the safe layer matures; for now,
//! [`LlamaLib::open`] returns a thin wrapper around `libloading::Library` so
//! consumers can wire up runtime selection logic and inspect symbol presence.

use std::fmt;
use std::path::{Path, PathBuf};

use libloading::Library;

/// Default file name of the `llama.cpp` shared library on the host platform.
#[must_use]
pub const fn default_lib_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "llama.dll"
    } else if cfg!(any(target_os = "macos", target_os = "ios")) {
        "libllama.dylib"
    } else {
        "libllama.so"
    }
}

/// Runtime handle to a dynamically loaded `llama.cpp` library.
#[derive(Debug)]
pub struct LlamaLib {
    handle: Library,
    path: PathBuf,
}

/// Errors that can occur while opening a `llama.cpp` dylib at runtime.
#[derive(Debug)]
#[non_exhaustive]
pub enum OpenError {
    /// The dynamic loader rejected the path (file missing, wrong format, or
    /// missing dependency such as `cudart64_12.dll`).
    Load {
        /// Path the loader was asked to open.
        path: PathBuf,
        /// Underlying loader error.
        source: libloading::Error,
    },
    /// A symbol expected to be exported by the library was not found.
    MissingSymbol {
        /// Symbol name that was queried.
        symbol: &'static str,
        /// Underlying loader error.
        source: libloading::Error,
    },
}

impl fmt::Display for OpenError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Load { path, source } => {
                write!(f, "could not load `{}`: {source}", path.display())
            }
            Self::MissingSymbol { symbol, source } => {
                write!(f, "library is missing the `{symbol}` symbol: {source}")
            }
        }
    }
}

impl std::error::Error for OpenError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Load { source, .. } | Self::MissingSymbol { source, .. } => Some(source),
        }
    }
}

impl LlamaLib {
    /// Load the `llama.cpp` shared library from `path`.
    ///
    /// The exact filename depends on the host; see [`default_lib_name`] for
    /// the conventional name used by [`LlamaLib::open_default`].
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
        let path = path.as_ref().to_path_buf();
        // SAFETY: Caller upholds the contract documented above (genuine
        // `llama.cpp` library, matching ABI). `libloading::Library::new` is
        // sound when those preconditions hold.
        let handle = unsafe { Library::new(&path) }.map_err(|source| OpenError::Load {
            path: path.clone(),
            source,
        })?;
        Ok(Self { handle, path })
    }

    /// Try to load the platform-default `llama.cpp` shared library by relying
    /// on the dynamic loader's standard search paths.
    ///
    /// # Errors
    /// Returns [`OpenError::Load`] if the loader cannot find the library.
    ///
    /// # Safety
    /// See [`LlamaLib::open`].
    pub unsafe fn open_default() -> Result<Self, OpenError> {
        // SAFETY: Forwards the caller's invariants to `open`.
        unsafe { Self::open(default_lib_name()) }
    }

    /// Resolve a named symbol from the library.
    ///
    /// # Errors
    /// Returns [`OpenError::MissingSymbol`] when the symbol is absent.
    ///
    /// # Safety
    /// The caller must guarantee that `T` matches the ABI of the symbol
    /// resolved at runtime; mismatching signatures produce undefined behaviour
    /// at the first call.
    pub unsafe fn resolve<T>(
        &self,
        name: &'static [u8],
    ) -> Result<libloading::Symbol<'_, T>, OpenError> {
        // SAFETY: Caller guarantees `T` matches the symbol's ABI; the symbol
        // lookup itself is sound for any valid (`Library`, name) pair.
        unsafe { self.handle.get(name) }.map_err(|source| OpenError::MissingSymbol {
            symbol: cstr_to_static_str(name),
            source,
        })
    }

    /// Borrow the underlying `libloading::Library` handle.
    ///
    /// Used by the high-level wrapper to populate its symbol cache. Direct
    /// consumers of `llamars-sys` rarely need this.
    #[must_use]
    pub const fn handle(&self) -> &Library {
        &self.handle
    }

    /// Path the library was loaded from.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// Convert the static byte slice used by `libloading` (which carries a
/// terminating NUL) back into a `&'static str` for diagnostic messages.
fn cstr_to_static_str(raw: &'static [u8]) -> &'static str {
    let end = raw.iter().position(|b| *b == 0).unwrap_or(raw.len());
    raw.get(..end)
        .and_then(|bytes| core::str::from_utf8(bytes).ok())
        .unwrap_or("<non-utf8 symbol name>")
}
