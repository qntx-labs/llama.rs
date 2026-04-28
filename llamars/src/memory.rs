//! Memory accounting helpers.
//!
//! Reports per-context KV cache, scratch buffers, and total RAM consumption
//! to support production capacity planning. Full implementation lands in M2.

use core::fmt;

/// Snapshot of memory usage in bytes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MemoryUsage {
    /// Bytes allocated for the model weights.
    pub weights: u64,
    /// Bytes allocated for the KV cache.
    pub kv_cache: u64,
    /// Scratch and miscellaneous bytes.
    pub scratch: u64,
}

impl MemoryUsage {
    /// Total bytes across all categories.
    #[must_use]
    pub const fn total(self) -> u64 {
        self.weights + self.kv_cache + self.scratch
    }
}

impl fmt::Display for MemoryUsage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "weights={}B, kv_cache={}B, scratch={}B, total={}B",
            self.weights,
            self.kv_cache,
            self.scratch,
            self.total()
        )
    }
}
