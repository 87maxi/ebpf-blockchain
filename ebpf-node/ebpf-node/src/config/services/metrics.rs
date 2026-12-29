//! NodeMetrics Service
//!
//! Provides node metrics and counters for observability.

use std::sync::atomic::{AtomicU64, Ordering};

/// NodeMetrics Service
///
/// Tracks node performance and health metrics:
/// - Blocks proposed
/// - Transactions processed
/// - Network statistics
///
/// Uses atomic counters for lock-free updates.
#[derive(Debug)]
pub struct NodeMetrics {
    /// Number of blocks proposed
    pub blocks_proposed: AtomicU64,
    /// Number of transactions processed
    pub transactions_processed: AtomicU64,
    /// Number of slashing events
    pub slashing_events: AtomicU64,
    /// Node start time
    pub start_time: std::time::Instant,
}

impl NodeMetrics {
    /// Create new NodeMetrics
    pub fn new() -> Self {
        Self {
            blocks_proposed: AtomicU64::new(0),
            transactions_processed: AtomicU64::new(0),
            slashing_events: AtomicU64::new(0),
            start_time: std::time::Instant::now(),
        }
    }

    /// Increment blocks proposed counter
    pub fn record_block_proposed(&self) {
        self.blocks_proposed.fetch_add(1, Ordering::Relaxed);
    }

    /// Record transaction processing
    pub fn record_transactions(&self, count: usize) {
        self.transactions_processed
            .fetch_add(count as u64, Ordering::Relaxed);
    }

    /// Record slashing event
    pub fn record_slashing_event(&self) {
        self.slashing_events.fetch_add(1, Ordering::Relaxed);
    }

    /// Get uptime in seconds
    pub fn uptime_seconds(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }

    /// Get current metrics snapshot
    pub fn snapshot(&self) -> MetricsSnapshot {
        MetricsSnapshot {
            blocks_proposed: self.blocks_proposed.load(Ordering::Relaxed),
            transactions_processed: self.transactions_processed.load(Ordering::Relaxed),
            slashing_events: self.slashing_events.load(Ordering::Relaxed),
            uptime_seconds: self.uptime_seconds(),
        }
    }
}

impl Default for NodeMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Snapshot of node metrics
#[derive(Debug, Clone)]
pub struct MetricsSnapshot {
    pub blocks_proposed: u64,
    pub transactions_processed: u64,
    pub slashing_events: u64,
    pub uptime_seconds: u64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_metrics_snapshot() {
        let metrics = NodeMetrics::new();
        
        metrics.record_block_proposed();
        metrics.record_block_proposed();
        metrics.record_transactions(5);

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.blocks_proposed, 2);
        assert_eq!(snapshot.transactions_processed, 5);
        assert_eq!(snapshot.slashing_events, 0);
    }

    #[test]
    fn test_metrics_concurrent_access() {
        let metrics = NodeMetrics::new();
        
        let handles: Vec<_> = (0..10)
            .map(|_| {
                std::thread::spawn(move || {
                    for _ in 0..100 {
                        metrics.record_block_proposed();
                    }
                })
            })
            .collect();

        for handle in handles {
            handle.join().unwrap();
        }

        let snapshot = metrics.snapshot();
        assert_eq!(snapshot.blocks_proposed, 1000); // 10 threads * 100
    }
}
