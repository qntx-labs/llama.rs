//! High-level emitter for `cargo:rustc-link-*` directives.
//!
//! Concentrating link decisions behind [`LinkPlan`] avoids a snake-pit of
//! `println!` calls scattered across every linking strategy and produces
//! deterministic output ordering — `rustc` is sensitive to the order in which
//! libraries appear on the link line, particularly on Linux.

#![allow(dead_code, reason = "populated incrementally during M1")]

use std::path::{Path, PathBuf};

use super::target::{Os, Target};

/// Library kind requested on the link line.
#[derive(Debug, Copy, Clone, Eq, PartialEq)]
pub enum LinkKind {
    /// `cargo:rustc-link-lib=static=<name>`.
    Static,
    /// `cargo:rustc-link-lib=dylib=<name>`.
    Dylib,
    /// `cargo:rustc-link-lib=framework=<name>` (Apple platforms only).
    Framework,
    /// `cargo:rustc-link-lib=<name>` (let `rustc` decide).
    Default,
}

/// A single library entry collected by [`LinkPlan`].
#[derive(Debug, Clone)]
struct LinkEntry {
    name: String,
    kind: LinkKind,
}

/// Ordered collection of search paths and library entries.
#[derive(Debug, Default)]
pub struct LinkPlan {
    search_dirs: Vec<PathBuf>,
    libs: Vec<LinkEntry>,
}

impl LinkPlan {
    /// Create an empty plan.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a native library search directory if it exists on disk.
    pub fn search_dir<P: Into<PathBuf>>(&mut self, dir: P) -> &mut Self {
        let dir = dir.into();
        if dir.is_dir() && !self.search_dirs.iter().any(|d| d == &dir) {
            self.search_dirs.push(dir);
        }
        self
    }

    /// Add a search directory unconditionally, even if it does not currently
    /// exist (useful for paths that are populated later in the build).
    pub fn search_dir_force<P: Into<PathBuf>>(&mut self, dir: P) -> &mut Self {
        let dir = dir.into();
        if !self.search_dirs.iter().any(|d| d == &dir) {
            self.search_dirs.push(dir);
        }
        self
    }

    /// Push a library to be linked with the given [`LinkKind`].
    pub fn lib(&mut self, name: impl Into<String>, kind: LinkKind) -> &mut Self {
        let entry = LinkEntry {
            name: name.into(),
            kind,
        };
        if !self
            .libs
            .iter()
            .any(|e| e.name == entry.name && e.kind == entry.kind)
        {
            self.libs.push(entry);
        }
        self
    }

    /// Convenience: link a static library.
    pub fn static_lib(&mut self, name: impl Into<String>) -> &mut Self {
        self.lib(name, LinkKind::Static)
    }

    /// Convenience: link a dynamic library.
    pub fn dylib(&mut self, name: impl Into<String>) -> &mut Self {
        self.lib(name, LinkKind::Dylib)
    }

    /// Convenience: link an Apple framework.
    pub fn framework(&mut self, name: impl Into<String>) -> &mut Self {
        self.lib(name, LinkKind::Framework)
    }

    /// Convenience: link with the default kind.
    pub fn default_lib(&mut self, name: impl Into<String>) -> &mut Self {
        self.lib(name, LinkKind::Default)
    }

    /// Append the C++ standard library appropriate for the active target.
    pub fn cxx_stdlib(&mut self, target: &Target) -> &mut Self {
        if let Some(stdlib) = target.cxx_stdlib() {
            self.default_lib(stdlib);
        }
        self
    }

    /// Append Apple's stock frameworks needed by `llama.cpp` builds. No-op on
    /// non-Apple targets.
    pub fn apple_frameworks(&mut self, target: &Target) -> &mut Self {
        match target.os {
            Os::MacOs => {
                self.framework("Foundation").framework("Accelerate");
            }
            Os::Ios => {
                self.framework("Foundation").framework("CoreML");
            }
            _ => {}
        }
        self
    }

    /// Emit every accumulated directive on stdout for Cargo.
    pub fn emit(&self) {
        for dir in &self.search_dirs {
            println!("cargo:rustc-link-search=native={}", dir.display());
        }
        for entry in &self.libs {
            match entry.kind {
                LinkKind::Static => println!("cargo:rustc-link-lib=static={}", entry.name),
                LinkKind::Dylib => println!("cargo:rustc-link-lib=dylib={}", entry.name),
                LinkKind::Framework => println!("cargo:rustc-link-lib=framework={}", entry.name),
                LinkKind::Default => println!("cargo:rustc-link-lib={}", entry.name),
            }
        }
    }
}

/// Emit a single `cargo:<key>=<value>` metadata line. Used for inter-crate
/// communication via `DEP_LLAMA_<KEY>`.
pub fn export_metadata(key: &str, value: &str) {
    println!("cargo:{key}={value}");
}

/// Probe `dir` for a static library file matching the platform's naming
/// convention and return its path if found.
#[must_use]
pub fn find_static(dir: &Path, stem: &str, target: &Target) -> Option<PathBuf> {
    let candidate = dir.join(target.static_lib_name(stem));
    candidate.is_file().then_some(candidate)
}
