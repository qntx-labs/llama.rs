//! Friendly link-time error when no linking strategy is selected.
//!
//! This module is only compiled when the user has disabled every linking
//! strategy. The custom `link_name` payload renders as the linker's "undefined
//! symbol" message, surfacing the actionable next step instead of a confusing
//! C++ symbol name.

unsafe extern "C" {
    #[link_name = "\n\nThe `llamars-sys` crate could not link to llama.cpp because:\n\
        \t- no linking strategy feature is enabled (`download-binaries`, `source-build`, `load-dynamic`, or `system`).\n\
        \nTo fix this, either:\n\
        \t- enable the default `download-binaries` feature, or\n\
        \t- enable the `source-build` feature with the `llama.cpp` submodule checked out, or\n\
        \t- enable the `load-dynamic` feature and load the dylib at runtime, or\n\
        \t- enable the `system` feature and set `LLAMARS_LIB_PATH`.\n\n"]
    fn llamars_sys_no_linking_strategy() -> !;
}

#[used]
static _LINK_ERROR: unsafe extern "C" fn() -> ! = llamars_sys_no_linking_strategy;
