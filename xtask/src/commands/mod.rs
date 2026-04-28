//! Sub-commands invoked by the xtask CLI.
//!
//! Every module exposes a single `run(ctx, args)` entry point that parses its
//! own arguments and returns a [`crate::error::Error`].

pub mod ci;
pub mod gen_bindings;
pub mod submodule_bump;
