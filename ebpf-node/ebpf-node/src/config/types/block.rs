//! Block types module
//! Contains Block and BlockSummary types

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Block structure for the blockchain
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Block {
    pub height: u64,
    pub hash: String,
    pub parent_hash: String,
    pub proposer: String,
    pub timestamp: u64,
    pub transactions: Vec<String>,
    pub quorum_votes: u64,
    pub total_validators: u64,
}

impl Block {
    /// Compute SHA-256 hash of block - Cryptographic hash for security
    pub fn compute_hash(&self) -> String {
        let content = format!(
            "{}{}{}{}{}{}{}",
            self.height,
            self.parent_hash,
            self.proposer,
            self.timestamp,
            self.transactions.join(","),
            self.quorum_votes,
            self.total_validators
        );

        // Use SHA-256 for cryptographic security
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        let hash = hasher.finalize();

        // Format as hex string
        format!("0x{:x}", hash)
    }
}

/// Block summary for API responses
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockSummary {
    pub height: u64,
    pub hash: String,
    pub proposer: String,
    pub timestamp: u64,
    pub transactions: usize,
}
