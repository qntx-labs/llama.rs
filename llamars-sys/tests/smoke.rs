//! Compile-time smoke test: ensures the public surface of `llamars-sys` is
//! reachable from a downstream crate. Real symbol exercise happens once CI
//! produces non-stub bindings.

#![cfg(not(feature = "disable-linking"))]
#![allow(
    unused_imports,
    unused_crate_dependencies,
    clippy::tests_outside_test_module,
    reason = "asserting visibility of the public surface; symbol references arrive in M2"
)]

use llamars_sys as _;

const BUILD_VERSION: &str = env!("CARGO_PKG_VERSION");

#[test]
fn module_visible() {
    assert!(
        !BUILD_VERSION.is_empty(),
        "CARGO_PKG_VERSION must be present"
    );
}
