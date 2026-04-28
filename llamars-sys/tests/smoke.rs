//! Compile-time smoke test: ensures the public surface of `llamars-sys` is
//! reachable from a downstream crate. Real symbol exercise happens once CI
//! produces non-stub bindings.

#![allow(
    unused_imports,
    unused_crate_dependencies,
    unused_extern_crates,
    clippy::tests_outside_test_module,
    reason = "asserting visibility of the public surface; symbol references arrive in M2"
)]

use llamars_sys as _;

#[cfg(feature = "load-dynamic")]
use libloading as _;

#[cfg(not(feature = "disable-linking"))]
#[test]
fn module_visible() {
    let version = env!("CARGO_PKG_VERSION");
    assert!(!version.is_empty(), "CARGO_PKG_VERSION must be present");
}
