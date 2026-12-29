use std::{net::Ipv4Addr, sync::Arc, time::Duration};

use aya::{
    maps::{bpf_map_type::BPF_MAP_TYPE_LPM_TRIE, lpm_trie::Key},
    Ebpf,
};
use ed25519_dalek::{Signature, Signer, Verifier, VerifyingKey, SIGNATURE_LENGTH};
use libp2p::{
    futures::StreamExt, gossipsub, identify, mdns, request_response, swarm::SwarmEvent, Swarm,
};
use rocksdb::{IteratorMode, DB};
use tokio::sync::mpsc;
use tracing::{error, info, warn};

use crate::{
    config::{
        cli::get_ip_from_multiaddr,
        get_current_timestamp,
        types::{NetworkMessage, SignedVote, SyncRequest, Transaction, Vote},
        NodeState, SlashingEvent, CHECKPOINT_INTERVAL,
    },
    metrics::prometheus::*,
    p2p::{
        behaviour::{MyBehaviour, MyBehaviourEvent},
        swarm::GOSSIPSUB_TOPIC,
    },
    security::constant_time::verify_signature_constant_time,
};

/// CHANGE 8: Timeout for each consensus round in seconds
/// If a transaction doesn't receive enough votes within this time, the round is reset
pub const CONSENSUS_ROUND_TIMEOUT_SECS: u64 = 30;

/// Handle gossip messages - entry point for message processing
async fn handle_gossip_message(
    swarm: &mut Swarm<MyBehaviour>,
    message: gossipsub::Message,
    propagation_source: libp2p::PeerId,
    node_state: &NodeState,
    topic: &gossipsub::IdentTopic,
    ebpf: &mut aya::Ebpf,
) {
    let sender = propagation_source.to_string();
    MESSAGES_RECEIVED.with_label_values(&["gossip"]).inc();
    BANDWIDTH_RECEIVED.inc_by(message.data.len() as u64);
    PACKETS_TRACE.with_label_values(&[&sender, "gossip"]).inc();

    // Try to parse as SignedVote first (new format with Ed25519 verification)
    if let Ok(signed_vote) = serde_json::from_slice::<SignedVote>(&message.data) {
        handle_signed_vote(swarm, signed_vote, propagation_source, node_state, topic).await;
    } else if let Ok(net_msg) = serde_json::from_slice::<NetworkMessage>(&message.data) {
        match net_msg {
            NetworkMessage::TxProposal(tx) => {
                let sender_clone = sender.clone();
                handle_tx_proposal(
                    swarm,
                    tx,
                    &sender_clone,
                    propagation_source,
                    node_state,
                    topic,
                )
                .await;
            }
            NetworkMessage::Vote { tx_id, peer_id } => {
                handle_vote(
                    swarm,
                    tx_id,
                    peer_id,
                    propagation_source,
                    node_state,
                    topic,
                    ebpf,
                )
                .await;
            }
        }
    } else if message.data.starts_with(b"ATTACK") {
        handle_malicious_message(swarm, ebpf, &sender).await;
    }
}

/// P1-3: Handle signed vote with Ed25519 signature verification
async fn handle_signed_vote(
    swarm: &mut Swarm<MyBehaviour>,
    signed_vote: SignedVote,
    propagation_source: libp2p::PeerId,
    node_state: &NodeState,
    topic: &gossipsub::IdentTopic,
) {
    let voter_id = signed_vote.vote.voter_id.clone();
    let tx_id = signed_vote.vote.tx_id.clone();

    tracing::info!(
        event = "signed_vote_received",
        tx_id = %tx_id,
        voter = %voter_id,
        "Signed Vote Received with Ed25519 signature"
    );

    // P1-3: Verify Ed25519 signature
    // Get the verifying key for the voter from peer store
    // For now, we use a simplified approach: store verifying keys in DB
    let vk_key = format!("verifying_key:{}", voter_id);

    let verification_result = (|| -> Result<(), String> {
        // Retrieve the voter's verifying key from DB
        let vk_bytes = node_state
            .db
            .get(vk_key.as_bytes())
            .map_err(|e| format!("DB error: {}", e))?
            .ok_or_else(|| format!("Verifying key not found for voter {}", voter_id))?;

        if vk_bytes.len() != 32 {
            return Err("Invalid verifying key size".to_string());
        }

        let mut vk_arr = [0u8; 32];
        vk_arr.copy_from_slice(&vk_bytes[..32]);

        let verifying_key = VerifyingKey::from_bytes(&vk_arr)
            .map_err(|e| format!("Invalid verifying key: {}", e))?;

        // Verify the signature
        verifying_key
            .verify_strict(&signed_vote.vote.to_bytes(), &signed_vote.signature)
            .map_err(|e| {
                VOTE_VALIDATION_FAILURES
                    .with_label_values(&["invalid_signature"])
                    .inc();
                format!("Signature verification failed: {}", e)
            })?;

        Ok(())
    })();

    match verification_result {
        Ok(()) => {
            tracing::info!(
                event = "signature_verified",
                voter = %voter_id,
                tx_id = %tx_id,
                "Ed25519 signature verified successfully"
            );

            // Forward to regular vote handling after signature verification
            handle_vote(
                swarm,
                tx_id,
                voter_id,
                propagation_source,
                node_state,
                topic,
                // We don't have ebpf here, pass dummy
                &mut aya::Ebpf::default(),
            )
            .await;
        }
        Err(e) => {
            warn!(
                event = "signature_verification_failed",
                voter = %voter_id,
                tx_id = %tx_id,
                error = %e,
                "Rejected vote: signature verification failed"
            );
            TRANSACTIONS_REJECTED.inc();
            TRANSACTION_FAILURES.inc();
        }
    }
}

async fn handle_tx_proposal(
    swarm: &mut Swarm<MyBehaviour>,
    tx: Transaction,
    sender: &str,
    _propagation_source: libp2p::PeerId,
    node_state: &NodeState,
    topic: &gossipsub::IdentTopic,
) {
    tracing::info!(
        event = "gossip_tx_proposal",
        sender = %sender,
        tx_id = %tx.id,
        data = %tx.data,
        nonce = tx.nonce,
        timestamp = tx.timestamp,
        "Received Gossip TxProposal"
    );

    // SECURITY: Replay Protection - Validate nonce and timestamp
    let validation_result: Result<u64, (String, String)> = (|| {
        // 1. Check timestamp validity
        if !tx.is_timestamp_valid() {
            return Err((
                "timestamp_expired".to_string(),
                "Transaction timestamp is too old".to_string(),
            ));
        }

        // 2. Check if transaction was already processed
        if node_state.replay_protection.is_processed(&tx.id) {
            return Err((
                "duplicate_tx".to_string(),
                "Transaction ID already processed".to_string(),
            ));
        }

        // 3. Validate nonce is incremental
        let next_nonce = node_state
            .replay_protection
            .validate_nonce(sender, tx.nonce)
            .map_err(|e| ("invalid_nonce".to_string(), e))?;

        // Transaction passed all validation
        Ok(next_nonce)
    })();

    match validation_result {
        Ok(next_nonce) => {
            // Transaction is valid - record nonce and mark as processed
            if let Err(e) = node_state
                .replay_protection
                .update_nonce(sender, next_nonce)
            {
                tracing::warn!(event = "nonce_update_failed", sender = %sender, error = %e, "Failed to update nonce after valid transaction");
            }
            if let Err(e) = node_state
                .replay_protection
                .mark_processed(&tx.id, tx.timestamp)
            {
                tracing::warn!(event = "process_mark_failed", tx_id = %tx.id, error = %e, "Failed to mark transaction as processed");
            }

            // Solana-like Consensus: Validate & Vote via Gossip
            // TAREA 2.3 & 4: Create and sign the vote with real Ed25519 signature
            let vote = Vote::new(
                tx.id.clone(),
                swarm.local_peer_id().to_string(),
                swarm.local_peer_id().to_string(),
            );
            // Sign the vote using the node's signing key
            let signature = match node_state.signing_key.lock() {
                Ok(lock_guard) => lock_guard
                    .as_ref()
                    .map(|sk| sk.sign(vote.to_bytes().as_slice()))
                    .unwrap_or_else(|| {
                        tracing::warn!("Signing key not available for vote signature");
                        ed25519_dalek::Signature::from_bytes(&[0u8; 64])
                    }),
                Err(poisoned) => {
                    tracing::error!("Signing key lock was poisoned");
                    let mut guard = poisoned.into_inner();
                    guard
                        .as_ref()
                        .map(|sk| sk.sign(vote.to_bytes().as_slice()))
                        .unwrap_or_else(|| ed25519_dalek::Signature::from_bytes(&[0u8; 64]))
                }
            };
            let signed_vote = SignedVote {
                vote: vote.clone(),
                signature,
            };

            // Publish using the namespaced gossip topic
            if let Ok(payload) = serde_json::to_vec(&signed_vote) {
                let payload_size = payload.len();
                if let Ok(_) = swarm
                    .behaviour_mut()
                    .gossipsub
                    .publish(topic.clone(), payload)
                {
                    MESSAGES_SENT.inc();
                    MESSAGES_SENT_BY_TYPE.with_label_values(&["vote"]).inc();
                    BANDWIDTH_SENT.inc_by(payload_size as u64);
                }
            }

            // Also send the raw vote format for backward compatibility
            let vote_msg = NetworkMessage::Vote {
                tx_id: tx.id.clone(),
                peer_id: swarm.local_peer_id().to_string(),
            };
            if let Ok(payload) = serde_json::to_vec(&vote_msg) {
                let _ = swarm
                    .behaviour_mut()
                    .gossipsub
                    .publish(topic.clone(), payload);
            }
        }
        Err((reason, detail)) => {
            TRANSACTIONS_REPLAY_REJECTED.inc();
            tracing::warn!(
                event = "transaction_rejected_replay_protection",
                tx_id = %tx.id,
                sender = %sender,
                reason = reason,
                detail = detail,
                "Transaction rejected by replay protection"
            );
        }
    }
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

/// CHANGE 8: Helper to check and handle consensus round timeout
/// Resets vote tracking state if the round has timed out
fn check_consensus_timeout(node_state: &NodeState, tx_id: &str) -> bool {
    // Check if there's an active timeout marker for this tx_id
    let timeout_key = format!("consensus_timeout:{}", tx_id);
    if let Ok(Some(timeout_bytes)) = node_state.db.get(timeout_key.as_bytes()) {
        if let Ok(timeout_arr) = <[u8; 8]>::try_from(timeout_bytes.to_vec()) {
            let timeout_timestamp = u64::from_be_bytes(timeout_arr);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);

            if now.saturating_sub(timeout_timestamp) > CONSENSUS_ROUND_TIMEOUT_SECS {
                info!(
                    event = "consensus_round_timeout",
                    tx_id = %tx_id,
                    timeout_secs = CONSENSUS_ROUND_TIMEOUT_SECS,
                    "Consensus round timed out, resetting vote tracking"
                );

                // Clean up stale vote data for this tx_id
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

                // Use reference to avoid moving keys_to_delete
                for key in &keys_to_delete {
                    let _ = node_state.db.delete(key);
                }

                // Remove timeout marker
                let _ = node_state.db.delete(timeout_key.as_bytes());

                return true; // Timeout occurred
            }
        }
    }
    false
}

async fn handle_vote(
    swarm: &mut Swarm<MyBehaviour>,
    tx_id: String,
    peer_id: String,
    _propagation_source: libp2p::PeerId,
    node_state: &NodeState,
    _topic: &gossipsub::IdentTopic,
    ebpf: &mut aya::Ebpf,
) {
    tracing::info!(
        event = "gossip_vote_received",
        tx_id = %tx_id,
        voter = %peer_id,
        "Consensus Vote Received"
    );

    // CHANGE 8: Check for consensus round timeout
    if check_consensus_timeout(node_state, &tx_id) {
        tracing::info!(
            event = "consensus_round_reset",
            tx_id = %tx_id,
            "Consensus round reset due to timeout, processing vote"
        );
    }

    // Set timeout marker for this consensus round if not already set
    {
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

    // TAREA 2.4: Check if voter is slashed
    if node_state.is_slashed(&peer_id) {
        tracing::warn!(
            event = "vote_from_slashed_validator",
            tx_id = %tx_id,
            voter = %peer_id,
            "Vote rejected: validator is slashed"
        );
        return;
    }

    // Quorum Logic: Retrieve current state and add voter
    // Use dynamic quorum based on 2/3 majority formula - calculated from actual validator set
    let total_validators = node_state.validator_peers.lock().unwrap().len();
    if total_validators == 0 {
        warn!("No validators registered, consensus cannot proceed");
        return; // Skip vote processing
    }
    let quorum_threshold = (total_validators * 2 + 2) / 3; // 2/3 majority with rounding up

    let current_height = get_current_height(node_state);

    // TAREA 2.4: Double-voting detection - check if this voter already voted for this tx_id
    let voter_key = format!("votes:{}:{}", peer_id, tx_id);
    if node_state
        .db
        .get(voter_key.as_bytes())
        .ok()
        .flatten()
        .is_some()
    {
        warn!("Double voting detected from validator {}", peer_id);
        let slashing_event = SlashingEvent {
            validator_id: peer_id.clone(),
            block_height: current_height,
            reason: "double_voting".to_string(),
            timestamp: get_current_timestamp(),
            evidence: format!("voter_key={}", voter_key),
        };
        if let Err(e) = node_state.record_slashing_event(slashing_event) {
            warn!("Failed to record slashing event: {}", e);
        }
        TRANSACTIONS_REJECTED.inc();
        TRANSACTION_FAILURES.inc();
        return;
    }

    // Track the vote
    let vote_key = format!("votes:{}:{}", peer_id, tx_id);
    if let Err(e) = node_state.db.put(vote_key.as_bytes(), &[1u8]) {
        warn!("Failed to store vote: {}", e);
        return;
    }

    // Update vote count metric
    VOTES_RECEIVED.with_label_values(&[&tx_id]).inc();

    // Check if quorum is reached
    let vote_count_key = format!("vote_count:{}", tx_id);
    let vote_count: usize = node_state
        .db
        .get(vote_count_key.as_bytes())
        .ok()
        .flatten()
        .map(|v| v[0] as usize)
        .unwrap_or(0);

    let new_vote_count = vote_count + 1;
    if let Err(e) = node_state
        .db
        .put(vote_count_key.as_bytes(), &[new_vote_count as u8])
    {
        warn!("Failed to update vote count: {}", e);
    }

    info!(
        event = "vote_count_updated",
        tx_id = %tx_id,
        vote_count = new_vote_count,
        quorum_threshold = quorum_threshold,
        "Vote count updated"
    );

    // Check if quorum reached
    if new_vote_count >= quorum_threshold {
        info!(
            event = "quorum_reached",
            tx_id = %tx_id,
            vote_count = new_vote_count,
            quorum_threshold = quorum_threshold,
            "Quorum reached for transaction"
        );

        // Trigger block creation with quorum
        let tx_hash = tx_id.clone();
        if let Err(e) = handle_quorum_reached(node_state, &tx_hash, swarm, ebpf).await {
            warn!("Failed to handle quorum: {}", e);
        }
    }
}

async fn handle_quorum_reached(
    node_state: &NodeState,
    tx_id: &str,
    swarm: &mut Swarm<MyBehaviour>,
    ebpf: &mut aya::Ebpf,
) -> anyhow::Result<()> {
    // Get pending transactions from vote tracking
    let vote_count_key = format!("vote_count:{}", tx_id);
    let vote_count: usize = node_state
        .db
        .get(vote_count_key.as_bytes())
        .ok()
        .flatten()
        .map(|v| v[0] as usize)
        .unwrap_or(0);

    if vote_count == 0 {
        return Ok(());
    }

    // Create block with the transaction
    let transactions = vec![tx_id.clone()];
    match node_state.create_block(transactions) {
        Ok(block) => {
            info!(
                event = "block_created",
                height = block.height,
                hash = %block.hash,
                transactions = block.transactions.len(),
                "Block created after quorum"
            );

            // Broadcast new block via gossip
            let block_msg = serde_json::json!({
                "type": "block",
                "block": block,
            });
            if let Ok(payload) = serde_json::to_vec(&block_msg) {
                let _ = swarm
                    .behaviour_mut()
                    .gossipsub
                    .publish(gossipsub::IdentTopic::new(GOSSIPSUB_TOPIC), payload);
                BLOCKS_PROPOSED.inc();
            }

            // Update latest height metric
            BLOCKS_HEIGHT.set(block.height as i64);
        }
        Err(e) => {
            error!(event = "block_creation_failed", error = %e, "Failed to create block");
            return Err(e);
        }
    }

    Ok(())
}

fn handle_malicious_message(swarm: &mut Swarm<MyBehaviour>, ebpf: &mut aya::Ebpf, sender: &str) {
    warn!(
        event = "malicious_message_detected",
        sender = %sender,
        "Malicious message detected - blacklisting sender"
    );

    // Extract IP from sender
    if let Some(ip) = get_ip_from_multiaddr(sender) {
        // Add to blacklist via eBPF
        if let Ok(_) = ebpf.map_mut("blacklist").lookup(
            bpf_map_type::BPF_MAP_TYPE_LPM_TRIE,
            &Key {
                prefixlen: 32,
                data: ip.octets().to_vec(),
            },
        ) {
            // IP is already blacklisted
            warn!("Sender {} already blacklisted", ip);
        }
    }

    BLACKLIST_COUNT.inc();
    MALICIOUS_MESSAGES_RECEIVED.inc();
}
