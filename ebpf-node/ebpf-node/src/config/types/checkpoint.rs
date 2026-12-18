//! Checkpoint and slashing types module
//! Contains Checkpoint and SlashingEvent types

use serde::{Deserialize, Serialize};

/// Checkpoint interval for block creation
pub const CHECKPOINT_INTERVAL: u64 = 100;

/// Checkpoint structure for state snapshots
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Checkpoint {
    pub height: u64,
    pub state_root: String,
    pub timestamp: u64,
    pub validators: Vec<String>,
    pub signature: Vec<u8>,
}

/// Slashing event for validator misbehavior
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SlashingEvent {
    pub validator_id: String,
    pub block_height: u64,
    pub reason: String,
    pub timestamp: u64,
    pub evidence: String,
}
