//! Transaction types module
//! Contains Transaction and NetworkMessage types

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::config::get_current_timestamp;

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
    /// Transaction hash (SHA-256) - computed from id + data + nonce + timestamp
    #[serde(default)]
    pub hash: String,
    pub data: String,
    /// Nonce is a monotonically increasing counter per sender to prevent replay attacks
    #[serde(default)]
    pub nonce: u64,
    /// Unix timestamp when the transaction was created (seconds since epoch)
    #[serde(default)]
    pub timestamp: u64,
}

impl Transaction {
    /// Create a new transaction with current timestamp and compute hash
    pub fn new(id: String, data: String, nonce: u64) -> Self {
        let mut tx = Self {
            id,
            hash: String::new(),
            data,
            nonce,
            timestamp: Self::current_timestamp(),
        };
        // Compute hash after creation
        tx.hash = tx.compute_hash();
        tx
    }

    /// Compute SHA-256 hash of transaction - Cryptographic hash for security
    pub fn compute_hash(&self) -> String {
        let content = format!(
            "{}{}{}{}",
            self.id,
            self.data,
            self.nonce,
            self.timestamp
        );

        // Use SHA-256 for cryptographic security
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let hash = hasher.finalize();

        // Format as hex string
        format!("0x{:x}", hash)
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

    /// Verify transaction integrity
    pub fn verify(&self) -> anyhow::Result<()> {
        // Validate hash is not empty
        if self.hash.is_empty() {
            anyhow::bail!("Transaction hash is empty");
        }

        // Validate timestamp is not too old
        if !self.is_timestamp_valid() {
            anyhow::bail!("Transaction timestamp expired");
        }

        // Validate data is not empty
        if self.data.is_empty() {
            anyhow::bail!("Transaction data is empty");
        }

        Ok(())
    }
}

/// Network message types for P2P communication
#[derive(Clone, Serialize, Deserialize, Debug)]
pub enum NetworkMessage {
    TxProposal(Transaction),
    Vote { tx_id: String, peer_id: String },
}

/// Sync request type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRequest;

/// Sync response type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResponse {
    pub transactions: Vec<Transaction>,
}
