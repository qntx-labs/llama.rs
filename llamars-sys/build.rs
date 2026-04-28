#![doc = "Build script for the llamars-sys crate."]
#![allow(
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    unreachable_pub,
    missing_docs,
    unused_crate_dependencies
)]

#[path = "build/mod.rs"]
mod build;

fn main() {
    build::run();
}
