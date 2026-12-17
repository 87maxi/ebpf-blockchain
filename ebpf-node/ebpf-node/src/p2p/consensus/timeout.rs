//! Timeout management module
//! Handles consensus round timeout detection and cleanup

use std::sync::Arc;

use crate::config::node::NodeState;

/// Check if consensus round has timed out
///
/// Returns true if the timeout has expired and cleanup was performed
pub fn check_consensus_timeout(node_state: &NodeState, tx_id: &str) -> bool {
    let timeout_key = format!("consensus_timeout:{}", tx_id);

    if let Ok(Some(timeout_bytes)) = node_state.db.get(timeout_key.as_bytes()) {
        if let Ok(timeout_arr) = <[u8; 8]>::try_from(timeout_bytes.to_vec()) {
            let timeout_timestamp = u64::from_be_bytes(timeout_arr);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);

            if now.saturating_sub(timeout_timestamp)
                > super::super::consensus::CONSENSUS_ROUND_TIMEOUT_SECS
            {
                log_timeout_event(tx_id);
                cleanup_stale_votes(node_state, tx_id);
                let _ = node_state.db.delete(timeout_key.as_bytes());
                return true;
            }
        }
    }
    false
}

/// Set consensus timeout marker for a transaction
pub fn set_consensus_timeout(node_state: &NodeState, tx_id: &str) {
    let timeout_key = format!("consensus_timeout:{}", tx_id);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    // Only set if not already set (non-overwrite)
    if node_state
        .db
        .get(timeout_key.as_bytes())
        .ok()
        .flatten()
        .is_none()
    {
        let _ = node_state.db.put(&timeout_key, now.to_be_bytes());
    }
}

/// Log timeout event
fn log_timeout_event(tx_id: &str) {
    tracing::info!(
        event = "consensus_round_timeout",
        tx_id = %tx_id,
        timeout_secs = super::super::consensus::CONSENSUS_ROUND_TIMEOUT_SECS,
        "Consensus round timed out, resetting vote tracking"
    );
}

/// Clean up stale vote data for a tx_id
pub fn cleanup_stale_votes(node_state: &NodeState, tx_id: &str) {
    let iter = node_state.db.iterator(rocksdb::IteratorMode::Start);
    let keys_to_delete: Vec<Vec<u8>> = iter
        .filter_map(|item| {
            item.ok().and_then(|(k, _)| {
                if let Ok(key_str) = String::from_utf8(k.to_vec()) {
                    if key_str.starts_with(&format!("votes:{}:", tx_id)) {
                        Some(k.to_vec())
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
        })
        .collect();

    for key in &keys_to_delete {
        let _ = node_state.db.delete(key);
    }
}
