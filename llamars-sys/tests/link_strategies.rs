//! Compile-time validation of linking strategies.
//!
//! Property under test: at least one linking-strategy feature is active per
//! build. When multiple are active simultaneously (e.g. `--all-features`),
//! the build script chooses a deterministic fallback by priority — the
//! invariant we care about for downstream consumers is therefore "non-empty",
//! not "exactly one".

#![allow(
    unused_crate_dependencies,
    clippy::tests_outside_test_module,
    reason = "the linking-strategy invariant does not require referencing any symbol"
)]

use llamars_sys as _;

const LINKING_FEATURES: [(&str, bool); 5] = [
    ("download-binaries", cfg!(feature = "download-binaries")),
    ("source-build", cfg!(feature = "source-build")),
    ("load-dynamic", cfg!(feature = "load-dynamic")),
    ("system", cfg!(feature = "system")),
    ("disable-linking", cfg!(feature = "disable-linking")),
];

#[test]
fn at_least_one_linking_feature_is_active() {
    let any_active = LINKING_FEATURES.iter().any(|(_, on)| *on);
    assert!(
        any_active,
        "no linking-strategy feature is active; enable one of: {:?}",
        LINKING_FEATURES.map(|(n, _)| n)
    );
}
