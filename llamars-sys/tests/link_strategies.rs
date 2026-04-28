//! Compile-time validation of mutually exclusive linking strategies.
//!
//! Property under test: exactly one of the linking-strategy features is
//! active per build. The matrix is enforced inside the build script; this
//! test re-asserts the invariant at the Rust level so accidental feature
//! combinations surface as test failures rather than obscure linker errors.

#![allow(
    unused_crate_dependencies,
    clippy::tests_outside_test_module,
    reason = "the linking-strategy invariant does not require referencing any symbol"
)]

use llamars_sys as _;

const LINKING_FEATURES: [bool; 5] = [
    cfg!(feature = "download-binaries"),
    cfg!(feature = "source-build"),
    cfg!(feature = "load-dynamic"),
    cfg!(feature = "system"),
    cfg!(feature = "disable-linking"),
];

#[test]
fn exactly_one_linking_feature_is_active() {
    let active = LINKING_FEATURES.iter().filter(|x| **x).count();
    assert_eq!(
        active, 1,
        "expected exactly one linking-strategy feature to be active, found {active}"
    );
}
