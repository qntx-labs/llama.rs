//! `cargo xtask submodule-bump` — move the `llama.cpp` submodule and refresh
//! committed bindings.
//!
//! The intent is to mirror what `submodule-bump.yml` does in CI so that local
//! dry-runs are possible. Bindings regeneration is delegated to the
//! cross-platform `bindings-gen.yml` workflow because each target needs its
//! own libclang.

use crate::ctx::Context;
use crate::error::Error;

pub fn run(ctx: &Context, args: &[String]) -> Result<(), Error> {
    let tag = parse_tag(args);

    println!("[xtask] git submodule update --init --recursive");
    ctx.capture("git", &["submodule", "update", "--init", "--recursive"])?;

    let submodule_dir = ctx.sys_dir().join("llama.cpp");
    if let Some(tag) = tag.as_deref() {
        println!("[xtask] checking out llama.cpp@{tag}");
        run_in(
            ctx,
            submodule_dir.to_str().unwrap_or("."),
            &["fetch", "--tags", "--depth", "1", "origin", "tag", tag],
        )?;
        run_in(
            ctx,
            submodule_dir.to_str().unwrap_or("."),
            &["checkout", tag],
        )?;
    } else {
        println!("[xtask] pulling latest master");
        run_in(
            ctx,
            submodule_dir.to_str().unwrap_or("."),
            &["fetch", "origin", "master"],
        )?;
        run_in(
            ctx,
            submodule_dir.to_str().unwrap_or("."),
            &["checkout", "origin/master"],
        )?;
    }

    println!(
        "[xtask] reminder: now run `cargo xtask gen-bindings` (per-target) and commit the deltas"
    );
    Ok(())
}

fn parse_tag(args: &[String]) -> Option<String> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--tag" {
            return iter.next().cloned();
        }
    }
    None
}

fn run_in(_ctx: &Context, dir: &str, args: &[&str]) -> Result<(), Error> {
    use std::process::Command;
    let mut cmd = Command::new("git");
    cmd.current_dir(dir).args(args);
    let status = cmd.status()?;
    if !status.success() {
        return Err(Error::CommandFailed {
            command: format!("git {}", args.join(" ")),
            status,
        });
    }
    Ok(())
}
