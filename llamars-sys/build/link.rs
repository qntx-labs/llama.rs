//! Helpers for emitting `cargo:rustc-link-*` directives.
//!
//! Centralising these calls avoids subtle bugs from typos in directive names
//! and makes it easy to swap in alternative search-path discovery later.

#![allow(dead_code, reason = "populated incrementally during M1")]

use std::path::Path;

pub fn add_search_dir(dir: &Path) {
    if dir.is_dir() {
        println!("cargo:rustc-link-search=native={}", dir.display());
    }
}

pub fn add_search_dir_explicit(dir: &Path) {
    println!("cargo:rustc-link-search=native={}", dir.display());
}

pub fn link_static(name: &str) {
    println!("cargo:rustc-link-lib=static={name}");
}

pub fn link_dylib(name: &str) {
    println!("cargo:rustc-link-lib=dylib={name}");
}

pub fn link_framework(name: &str) {
    println!("cargo:rustc-link-lib=framework={name}");
}

pub fn link_default(name: &str) {
    println!("cargo:rustc-link-lib={name}");
}

pub fn export_metadata(key: &str, value: &str) {
    println!("cargo:{key}={value}");
}
