//! Integration Tests for eBPF Blockchain
//!
//! Comprehensive test suite covering:
//! - Consensus mechanism
//! - Block validation
//! - Transaction processing
//! - Security features
//! - Network communication

mod consensus;
mod security;
mod blocks;
mod transactions;
mod network;
mod benchmarks;

/// Common test utilities
pub mod common {
    use libp2p::PeerId;
    use std::time::Instant;

    /// Generate test peer IDs
    pub fn generate_peers(count: usize) -> Vec<PeerId> {
        (0..count)
            .map(|_| PeerId::random())
            .collect()
    }

    /// Measure function execution time
    pub fn measure<T, F>(f: F) -> (T, std::time::Duration)
    where
        F: FnOnce() -> T,
    {
        let start = Instant::now();
        let result = f();
        let duration = start.elapsed();
        (result, duration)
    }

    /// Generate deterministic test data
    pub fn generate_test_data(size: usize) -> Vec<u8> {
        (0..size).map(|i| (i % 256) as u8).collect()
    }

    /// Create test block height
    pub fn test_heights(count: usize) -> Vec<u64> {
        (0..count).map(|i| (i + 1) as u64).collect()
    }
}
