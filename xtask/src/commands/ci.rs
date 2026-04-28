//! `cargo xtask ci` — run the full local CI gate (fmt, clippy, test, doc).

use crate::ctx::Context;
use crate::error::Error;

pub fn run(ctx: &Context, _args: &[String]) -> Result<(), Error> {
    println!("[xtask] cargo fmt --all --check");
    ctx.cargo(["fmt", "--all", "--check"])?;

    println!("[xtask] cargo clippy --workspace --all-targets --no-deps -- -D warnings");
    ctx.cargo([
        "clippy",
        "--workspace",
        "--all-targets",
        "--no-deps",
        "--",
        "-D",
        "warnings",
    ])?;

    println!("[xtask] cargo test --workspace");
    ctx.cargo(["test", "--workspace"])?;

    println!("[xtask] cargo doc --workspace --no-deps (with RUSTDOCFLAGS=-D warnings)");
    ctx.cargo_with_env(
        ["doc", "--workspace", "--no-deps"],
        [("RUSTDOCFLAGS", "-D warnings")],
    )?;

    println!("[xtask] CI gate passed");
    Ok(())
}
