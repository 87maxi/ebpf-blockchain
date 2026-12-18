//! Vote handler module
//! Handles consensus vote processing and quorum logic

use std::sync::Arc;

use aya::Ebpf;
use libp2p::{gossipsub, swarm::Swarm, PeerId};
use tracing::{info, warn};

use crate::config::node::{get_current_timestamp, NodeState, Vote, CHECKPOINT_INTERVAL};
use crate::metrics::prometheus::*;
use crate::p2p::behaviour::MyBehaviour;

/// Handle consensus votes and validate quorum
///
/// This handler:
/// 1. Checks for consensus round timeout
/// 2. Validates voter is not slashed
/// 3. Detects double-voting
/// 4. Tracks votes and checks quorum
/// 5. Creates blocks when quorum is reached
pub async fn handle_vote(
    swarm: &mut Swarm<MyBehaviour>,
    tx_id: String,
    peer_id: String,
    _propagation_source: PeerId,
    node_state: Arc<NodeState>,
    _topic: &gossipsub::IdentTopic,
    ebpf: &mut Ebpf,
) {
    info!(
        event = "gossip_vote_received",
        tx_id = %tx_id,
        voter = %peer_id,
        "Consensus Vote Received"
    );

    // Check for consensus round timeout
    if check_consensus_timeout(&node_state, &tx_id) {
        info!(
            event = "consensus_round_reset",
            tx_id = %tx_id,
            "Consensus round reset due to timeout, processing vote"
        );
    }

    // Set timeout marker for this consensus round if not already set
    set_consensus_timeout(&node_state, &tx_id);

    // Check if voter is slashed
    if node_state.is_slashed(&peer_id) {
        warn!(
            event = "vote_from_slashed_validator",
            tx_id = %tx_id,
            voter = %peer_id,
            "Vote rejected: validator is slashed"
        );
        return;
    }

    // Validate quorum threshold
    if let Err(e) = validate_quorum_threshold(&node_state) {
        warn!("Quorum validation failed: {}", e);
        return;
    }

    // Check for double-voting
    if let Err(e) = check_double_voting(&node_state, &peer_id, &tx_id) {
        warn!("Double voting detected: {}", e);
        return;
    }

    // Process vote and track voters
    if let Err(e) = track_vote(&node_state, &tx_id, &peer_id) {
        warn!("Failed to track vote: {}", e);
        return;
    }

    // Check if quorum reached
    if let Ok(Some(consensus_result)) = check_quorum_reached(&node_state, &tx_id) {
        if consensus_result {
            on_quorum_reached(&node_state, &tx_id, swarm, ebpf).await;
        }
    }
}

/// Check if consensus round has timed out
fn check_consensus_timeout(node_state: &NodeState, tx_id: &str) -> bool {
    let timeout_key = format!("consensus_timeout:{}", tx_id);
    if let Ok(Some(timeout_bytes)) = node_state.db.get(timeout_key.as_bytes()) {
        if let Ok(timeout_arr) = <[u8; 8]>::try_from(timeout_bytes.to_vec()) {
            let timeout_timestamp = u64::from_be_bytes(timeout_arr);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);

            if now.saturating_sub(timeout_timestamp)
                > super::super::p2p::CONSENSUS_ROUND_TIMEOUT_SECS
            {
                info!(
                    event = "consensus_round_timeout",
                    tx_id = %tx_id,
                    timeout_secs = super::super::p2p::CONSENSUS_ROUND_TIMEOUT_SECS,
                    "Consensus round timed out, resetting vote tracking"
                );

                cleanup_stale_votes(&node_state, tx_id);
                let _ = node_state.db.delete(timeout_key.as_bytes());

                return true;
            }
        }
    }
    false
}

/// Set consensus timeout marker
fn set_consensus_timeout(node_state: &NodeState, tx_id: &str) {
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

/// Validate that we have validators registered
fn validate_quorum_threshold(node_state: &NodeState) -> Result<(), String> {
    let total_validators = node_state.validator_peers.lock().unwrap().len();
    if total_validators == 0 {
        return Err("No validators registered".to_string());
    }
    Ok(())
}

/// Check for double-voting from the same validator
fn check_double_voting(node_state: &NodeState, peer_id: &str, tx_id: &str) -> Result<(), String> {
    let voter_key = format!("votes:{}:{}", peer_id, tx_id);
    if node_state
        .db
        .get(voter_key.as_bytes())
        .ok()
        .flatten()
        .is_some()
    {
        let current_height = get_current_height(node_state);
        let slashing_event = crate::config::node::SlashingEvent {
            validator_id: peer_id.to_string(),
            block_height: current_height,
            reason: "double_voting".to_string(),
            timestamp: get_current_timestamp(),
            evidence: format!("voter_key={}", voter_key),
        };
        let _ = node_state.record_slashing_event(slashing_event);

        DOUBLE_VOTE_ATTEMPTS.inc();
        VOTE_VALIDATION_FAILURES
            .with_label_values(&["duplicate"])
            .inc();
        TRANSACTIONS_REJECTED.inc();
        TRANSACTION_FAILURES.inc();

        Err("Double voting detected".to_string())
    } else {
        Ok(())
    }
}

/// Track a vote by recording it in the database
fn track_vote(node_state: &NodeState, tx_id: &str, peer_id: &str) -> Result<(), String> {
    // Record this vote to detect double-voting
    let voter_key = format!("votes:{}:{}", peer_id, tx_id);
    let _ = node_state.db.put(voter_key.as_bytes(), b"voted");
    DB_OPERATIONS.with_label_values(&["put"]).inc();

    // Get current voters and add new one
    let mut voters = std::collections::HashSet::new();
    if let Ok(Some(existing)) = node_state.db.get(tx_id.as_bytes()) {
        if let Ok(existing_str) = String::from_utf8(existing.to_vec()) {
            if let Ok(existing_voters) =
                serde_json::from_str::<std::collections::HashSet<String>>(&existing_str)
            {
                voters = existing_voters;
            }
        }
    }

    if voters.insert(peer_id.to_string()) {
        if let Ok(voters_json) = serde_json::to_string(&voters) {
            let _ = node_state.db.put(tx_id.as_bytes(), voters_json.as_bytes());
        }
    }

    Ok(())
}

/// Check if quorum has been reached
fn check_quorum_reached(node_state: &NodeState, tx_id: &str) -> Result<Option<bool>, String> {
    let total_validators = node_state.validator_peers.lock().unwrap().len();
    let quorum_threshold = (total_validators * 2 + 2) / 3;

    let mut voters = std::collections::HashSet::new();
    if let Ok(Some(existing)) = node_state.db.get(tx_id.as_bytes()) {
        if let Ok(existing_str) = String::from_utf8(existing.to_vec()) {
            if let Ok(existing_voters) =
                serde_json::from_str::<std::collections::HashSet<String>>(&existing_str)
            {
                voters = existing_voters;
            }
        }
    }

    VALIDATOR_COUNT.set(total_validators as i64);

    Ok(Some(voters.len() >= quorum_threshold))
}

/// Handle when quorum is reached
async fn on_quorum_reached(
    node_state: &NodeState,
    tx_id: &str,
    swarm: &mut Swarm<MyBehaviour>,
    ebpf: &mut Ebpf,
) {
    // Record consensus duration
    let timeout_key = format!("consensus_timeout:{}", tx_id);
    if let Ok(Some(timeout_bytes)) = node_state.db.get(timeout_key.as_bytes()) {
        if let Ok(timeout_arr) = <[u8; 8]>::try_from(timeout_bytes.to_vec()) {
            let start_timestamp = u64::from_be_bytes(timeout_arr);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let duration_ms = (now.saturating_sub(start_timestamp)) * 1000;
            CONSENSUS_DURATION.set(duration_ms as i64);

            CONSENSUS_LATENCY_MS
                .with_label_values(&["default", "finality"])
                .observe(duration_ms as f64);
        }
    }
    let _ = node_state.db.delete(timeout_key.as_bytes());

    TRANSACTIONS_CONFIRMED.inc();
    TRANSACTIONS_PROCESSED.inc();

    // Create block and checkpoint
    let voters = std::collections::HashSet::new(); // Simplified - in reality would fetch voters
    if let Ok(block) = node_state.create_block(vec![]) {
        BLOCKS_PROPOSED.inc();
        CONSENSUS_ROUNDS.inc();
        FINALITY_CHECKPOINTS.inc();

        if block.height % CHECKPOINT_INTERVAL == 0 {
            let _ = node_state.create_checkpoint(&block);
        }
    }

    info!(
        event = "quorum_reached",
        tx_id = %tx_id,
        "Quorum reached! Transaction confirmed."
    );
}

/// Get current block height from DB
fn get_current_height(node_state: &NodeState) -> u64 {
    node_state
        .db
        .get(b"latest_height".as_ref())
        .ok()
        .flatten()
        .and_then(|v| bincode::deserialize(&v).ok())
        .unwrap_or(0)
}

/// Clean up stale vote data for a tx_id
fn cleanup_stale_votes(node_state: &NodeState, tx_id: &str) {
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
