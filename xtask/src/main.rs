//! Project automation entry point.
//!
//! Run with `cargo xtask <task>` once `.cargo/config.toml` is in place. The
//! design follows the [`xtask` pattern](https://github.com/matklad/cargo-xtask)
//! popularised by `rust-analyzer`: zero external dependencies, pure-Rust
//! cross-platform shell scripting, no `make`/`bash`/`pwsh` required on the
//! host.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::exit,
    clippy::expect_used,
    unreachable_pub,
    clippy::error_impl_error,
    clippy::missing_errors_doc,
    clippy::missing_docs_in_private_items,
    missing_docs,
    reason = "xtask is an internal CLI binary; relaxed lints are appropriate"
)]

mod commands;
mod ctx;
mod error;

use std::process::ExitCode;

use crate::ctx::Context;
use crate::error::Error;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("xtask: {err}");
            let mut source = std::error::Error::source(&err);
            while let Some(cause) = source {
                eprintln!("  caused by: {cause}");
                source = cause.source();
            }
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Error> {
    let mut args = std::env::args().skip(1);
    let cmd = args.next();
    let rest: Vec<String> = args.collect();

    let ctx = Context::detect()?;
    match cmd.as_deref() {
        Some("gen-bindings") => commands::gen_bindings::run(&ctx, &rest),
        Some("ci") => commands::ci::run(&ctx, &rest),
        Some("submodule-bump") => commands::submodule_bump::run(&ctx, &rest),
        Some("help" | "--help" | "-h") | None => {
            print_help();
            Ok(())
        }
        Some(other) => Err(Error::UnknownCommand(other.to_owned())),
    }
}

fn print_help() {
    println!(
        "{}",
        r"
Available xtask commands:

  gen-bindings [--target <triple>]
      Regenerate the committed FFI bindings for one (or all) supported
      targets. Requires libclang and a working C/C++ toolchain on the host.

  ci
      Run the full local equivalent of the CI gate: fmt, clippy, test, doc.

  submodule-bump [--tag <tag>]
      Move the `llama.cpp` submodule to the requested tag (or the latest
      release on `master`) and regenerate every committed bindings file.

Run `cargo xtask <command> --help` for command-specific options.
"
        .trim_end()
    );
}
