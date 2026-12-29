//! Checkpoint and slashing types module
//! Contains Checkpoint and SlashingEvent types

use serde::{Deserialize, Serialize};

use crate::config::types::{BlockHash, ValidatorId};

/// Checkpoint interval for block creation
pub const CHECKPOINT_INTERVAL: u64 = 100;

/// Checkpoint structure for state snapshots with strong types
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Checkpoint {
    pub height: u64,
    pub state_root: BlockHash,
    pub timestamp: u64,
    pub validators: Vec<ValidatorId>,
    pub signature: Vec<u8>,
}

/// Slashing event for validator misbehavior with strong types
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SlashingEvent {
    pub validator_id: ValidatorId,
    pub block_height: u64,
    pub reason: String,
    pub timestamp: u64,
    pub evidence: String,
}

// =============================================================================
// Conversion methods
// =============================================================================

impl Checkpoint {
    /// Get validators as Vec<String> for legacy compatibility
    pub fn validators_as_strings(&self) -> Vec<String> {
        self.validators.iter().map(|v| v.to_base58()).collect()
    }
}

impl SlashingEvent {
    /// Create from string-based validator ID (for legacy data migration)
    pub fn from_legacy_string(
        validator_id_str: &str,
        block_height: u64,
        reason: String,
        evidence: String,
    ) -> Self {
        Self {
            validator_id: ValidatorId::from_base58(validator_id_str).unwrap_or_else(|_| {
                // Fallback: create a random PeerId for legacy data
                ValidatorId::from_peer_id(libp2p::PeerId::random())
            }),
            block_height,
            reason,
            timestamp: crate::config::node::get_current_timestamp(),
            evidence,
        }
    }
}
