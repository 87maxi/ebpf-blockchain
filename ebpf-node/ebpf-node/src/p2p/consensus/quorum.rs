//! Quorum management module
//! Handles quorum threshold calculation and validation

use std::sync::Arc;

use crate::config::node::NodeState;

/// Consensus round timeout in seconds
pub const CONSENSUS_ROUND_TIMEOUT_SECS: u64 = 30;

/// Calculate quorum threshold (2/3 majority with rounding up)
pub fn calculate_quorum_threshold(total_validators: usize) -> usize {
    (total_validators * 2 + 2) / 3
}

/// Validate quorum threshold
pub fn validate_quorum_threshold(node_state: &NodeState) -> Result<usize, String> {
    let total_validators = node_state.validator_peers.lock().unwrap().len();
    if total_validators == 0 {
        return Err("No validators registered".to_string());
    }
    Ok(calculate_quorum_threshold(total_validators))
}
