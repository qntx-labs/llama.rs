//! `cargo xtask gen-bindings` — regenerate committed FFI bindings.
//!
//! Drives `cargo build -p llamars-sys --features regenerate-bindings,…` for
//! the current host target and then copies `$OUT_DIR/bindings.rs` into
//! `llamars-sys/src/bindings/<target>.rs`. Cross-target generation is not
//! supported on a developer's host because bindgen requires a working clang
//! that matches the requested triple — for that, push to a branch and let
//! the `bindings-gen` GitHub Actions workflow do the work.

use std::fs;
use std::path::PathBuf;

use crate::ctx::Context;
use crate::error::Error;

const TARGETS: &[&str] = &[
    "x86_64-pc-windows-msvc",
    "aarch64-pc-windows-msvc",
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "aarch64-apple-darwin",
    "x86_64-apple-darwin",
];

pub fn run(ctx: &Context, args: &[String]) -> Result<(), Error> {
    let target = parse_target(args)?;
    let host_target = host_triple(ctx)?;

    let target = target.unwrap_or_else(|| host_target.clone());
    if target != host_target {
        return Err(Error::InvalidArgs(format!(
            "cross-generation requested ({target}) but host triple is `{host_target}`. \
             Cross bindgen requires matching libclang headers for the target; \
             run this command on a CI runner with the right toolchain instead."
        )));
    }

    if !TARGETS.contains(&target.as_str()) {
        return Err(Error::InvalidArgs(format!(
            "unsupported target `{target}`; supported: {TARGETS:?}"
        )));
    }

    println!("[xtask] regenerating bindings for {target}");

    ctx.cargo([
        "build",
        "-p",
        "llamars-sys",
        "--no-default-features",
        "--features",
        "regenerate-bindings,disable-linking",
        "--target",
        &target,
    ])?;

    let out = locate_out_bindings(ctx, &target)?;
    let dst = ctx
        .bindings_dir()
        .join(format!("{}.rs", target.replace('-', "_")));
    fs::copy(&out, &dst)?;
    println!("[xtask] wrote {}", dst.display());
    Ok(())
}

fn parse_target(args: &[String]) -> Result<Option<String>, Error> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--target" {
            return iter
                .next()
                .cloned()
                .map(Some)
                .ok_or_else(|| Error::InvalidArgs("--target requires a value".into()));
        }
    }
    Ok(None)
}

fn host_triple(ctx: &Context) -> Result<String, Error> {
    let output = ctx.capture("rustc", &["-vV"])?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout
        .lines()
        .find_map(|line| line.strip_prefix("host: ").map(str::to_owned))
        .ok_or_else(|| Error::InvalidArgs("could not parse host triple from `rustc -vV`".into()))
}

fn locate_out_bindings(ctx: &Context, target: &str) -> Result<PathBuf, Error> {
    let target_dir = ctx
        .workspace_root
        .join("target")
        .join(target)
        .join("debug")
        .join("build");
    let mut newest: Option<(std::time::SystemTime, PathBuf)> = None;
    for entry in fs::read_dir(&target_dir)? {
        let entry = entry?;
        let candidate = entry.path().join("out").join("bindings.rs");
        if !candidate.is_file() {
            continue;
        }
        let modified = entry.metadata()?.modified()?;
        if newest.as_ref().is_none_or(|(prev, _)| modified > *prev) {
            newest = Some((modified, candidate));
        }
    }
    newest.map(|(_, path)| path).ok_or_else(|| {
        Error::InvalidArgs(format!(
            "no `bindings.rs` found beneath `{}`",
            target_dir.display()
        ))
    })
}
