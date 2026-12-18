//! Transaction types module
//! Contains Transaction and NetworkMessage types

use serde::{Deserialize, Serialize};
use sha2::Digest;

use crate::config::node::get_current_timestamp;

/// Maximum allowed nonce age in seconds (5 minutes)
pub const NONCE_MAX_AGE_SECS: u64 = 300;

/// Prefix for nonce tracking keys in RocksDB
pub const NONCE_KEY_PREFIX: &str = "nonce:";

/// Prefix for processed transaction IDs (for deduplication)
pub const PROCESSED_TX_PREFIX: &str = "processed_tx:";

/// Transaction structure for the blockchain
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Transaction {
    pub id: String,
    pub data: String,
    /// Nonce is a monotonically increasing counter per sender to prevent replay attacks
    #[serde(default)]
    pub nonce: u64,
    /// Unix timestamp when the transaction was created (seconds since epoch)
    #[serde(default)]
    pub timestamp: u64,
}

impl Transaction {
    /// Create a new transaction with current timestamp
    pub fn new(id: String, data: String, nonce: u64) -> Self {
        Self {
            id,
            data,
            nonce,
            timestamp: Self::current_timestamp(),
        }
    }

    /// Get current Unix timestamp in seconds
    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_else(|_| 0)
    }

    /// Validate timestamp is within acceptable window
    pub fn is_timestamp_valid(&self) -> bool {
        let now = Self::current_timestamp();
        now.saturating_sub(self.timestamp) <= NONCE_MAX_AGE_SECS
    }
}

/// Network message types for P2P communication
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum NetworkMessage {
    TxProposal(Transaction),
    Vote { tx_id: String, peer_id: String },
}
