//! Build script logging that integrates with Cargo's diagnostic surface.
//!
//! - `info!` writes `cargo:warning=...` lines, which Cargo renders as build
//!   notes only when the script's exit code is non-zero or when `-vv` is used.
//! - `warning!` and `error!` always surface to the user regardless of verbosity.

#![allow(unused_macros, reason = "info macro is conditionally used")]

macro_rules! info {
    ($($arg:tt)*) => {{
        if std::env::var_os("LLAMARS_SYS_VERBOSE").is_some() {
            eprintln!("[llamars-sys] info: {}", format_args!($($arg)*));
        }
    }};
}

macro_rules! warning {
    ($($arg:tt)*) => {{
        println!("cargo:warning={}", format_args!($($arg)*));
    }};
}

macro_rules! error {
    ($($arg:tt)*) => {{
        println!("cargo:warning=ERROR: {}", format_args!($($arg)*));
        eprintln!("[llamars-sys] error: {}", format_args!($($arg)*));
    }};
}

pub(crate) use error;
pub(crate) use info;
#[allow(
    unused_imports,
    reason = "warning macro is conditionally used by future modules"
)]
pub(crate) use warning;
