//! Transaction handler module
//! Handles transaction proposals and signed votes

use std::sync::Arc;

use aya::Ebpf;
use ed25519_dalek::{Signature, VerifyingKey};
use libp2p::{gossipsub, swarm::Swarm, PeerId};
use tracing::{error, info, warn};

use crate::config::node::{
    get_current_timestamp, NetworkMessage, NodeState, SignedVote, Transaction, Vote,
};
use crate::metrics::prometheus::*;
use crate::p2p::behaviour::MyBehaviour;
use crate::p2p::fhe_consensus::ENCRYPTED_MESSAGE_PREFIX;
use crate::p2p::swarm::GOSSIPSUB_TOPIC;

/// Handle gossip messages - main entry point for message processing
pub async fn handle_gossip_message_inner(
    swarm: &mut Swarm<MyBehaviour>,
    message: gossipsub::Message,
    propagation_source: PeerId,
    node_state: &NodeState,
    topic: &gossipsub::IdentTopic,
    ebpf: &mut Ebpf,
) {
    let sender = propagation_source.to_string();
    MESSAGES_RECEIVED.with_label_values(&["gossip"]).inc();
    BANDWIDTH_RECEIVED.inc_by(message.data.len() as u64);

    // Track packet by source
    super::super::metrics::prometheus::PACKETS_TRACE
        .with_label_values(&&sender, "gossip")
        .inc();

    // Check for FHE-encrypted message
    if message
        .data
        .starts_with(ENCRYPTED_MESSAGE_PREFIX.as_bytes())
    {
        super::encrypted_handler::handle_encrypted_message(
            swarm,
            message,
            propagation_source,
            node_state,
            topic,
        )
        .await;
        return;
    }

    // Try to parse as SignedVote first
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
                super::vote_handler::handle_vote(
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
        super::malicious_handler::handle_malicious_message(swarm, ebpf, &sender).await;
    }
}

/// Handle signed vote with Ed25519 signature verification
pub async fn handle_signed_vote(
    swarm: &mut Swarm<MyBehaviour>,
    signed_vote: SignedVote,
    propagation_source: PeerId,
    node_state: &NodeState,
    topic: &gossipsub::IdentTopic,
) {
    let voter_id = signed_vote.vote.voter_id.clone();
    let tx_id = signed_vote.vote.tx_id.clone();

    info!(
        event = "signed_vote_received",
        tx_id = %tx_id,
        voter = %voter_id,
        "Signed Vote Received with Ed25519 signature"
    );

    // Verify Ed25519 signature
    let verification_result = verify_signature(&signed_vote, node_state);

    match verification_result {
        Ok(()) => {
            info!(
                event = "signature_verified",
                voter = %voter_id,
                tx_id = %tx_id,
                "Ed25519 signature verified successfully"
            );

            // Forward to regular vote handling
            super::vote_handler::handle_vote(
                swarm,
                tx_id,
                voter_id,
                propagation_source,
                node_state,
                topic,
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

/// Verify Ed25519 signature for a vote
fn verify_signature(signed_vote: &SignedVote, node_state: &NodeState) -> Result<(), String> {
    let voter_id = &signed_vote.vote.voter_id;
    let vk_key = format!("verifying_key:{}", voter_id);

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

    let verifying_key =
        VerifyingKey::from_bytes(&vk_arr).map_err(|e| format!("Invalid verifying key: {}", e))?;

    verifying_key
        .verify_strict(&signed_vote.vote.to_bytes(), &signed_vote.signature)
        .map_err(|e| {
            VOTE_VALIDATION_FAILURES
                .with_label_values(&["invalid_signature"])
                .inc();
            format!("Signature verification failed: {}", e)
        })?;

    Ok(())
}

/// Handle transaction proposal
pub async fn handle_tx_proposal(
    swarm: &mut Swarm<MyBehaviour>,
    tx: Transaction,
    sender: &str,
    _propagation_source: PeerId,
    node_state: &NodeState,
    topic: &gossipsub::IdentTopic,
) {
    info!(
        event = "gossip_tx_proposal",
        sender = %sender,
        tx_id = %tx.id,
        data = %tx.data,
        nonce = tx.nonce,
        timestamp = tx.timestamp,
        "Received Gossip TxProposal"
    );

    // Validate transaction
    let validation_result = validate_transaction(&tx, sender, node_state);

    match validation_result {
        Ok(next_nonce) => {
            // Update nonce and mark as processed
            let _ = node_state
                .replay_protection
                .update_nonce(sender, next_nonce);
            let _ = node_state
                .replay_protection
                .mark_processed(&tx.id, tx.timestamp);

            // Create and sign vote
            let vote = Vote::new(
                tx.id.clone(),
                swarm.local_peer_id().to_string(),
                swarm.local_peer_id().to_string(),
            );

            let signature = sign_vote(&vote, node_state);
            let signed_vote = SignedVote {
                vote: vote.clone(),
                signature,
            };

            // Publish signed vote
            publish_vote(swarm, topic, &signed_vote);

            // Also send raw vote format for backward compatibility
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
            warn!(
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

/// Validate transaction replay protection
fn validate_transaction(
    tx: &Transaction,
    sender: &str,
    node_state: &NodeState,
) -> Result<u64, (String, String)> {
    // Check timestamp validity
    if !tx.is_timestamp_valid() {
        return Err((
            "timestamp_expired".to_string(),
            "Transaction timestamp is too old".to_string(),
        ));
    }

    // Check if transaction was already processed
    if node_state.replay_protection.is_processed(&tx.id) {
        return Err((
            "duplicate_tx".to_string(),
            "Transaction ID already processed".to_string(),
        ));
    }

    // Validate nonce is incremental
    let next_nonce = node_state
        .replay_protection
        .validate_nonce(sender, tx.nonce)
        .map_err(|e| ("invalid_nonce".to_string(), e))?;

    Ok(next_nonce)
}

/// Sign vote using node's signing key
fn sign_vote(vote: &Vote, node_state: &NodeState) -> Signature {
    match node_state.signing_key.lock() {
        Ok(lock) => lock
            .as_ref()
            .map(|sk| sk.sign(vote.to_bytes().as_slice()))
            .unwrap_or_else(|| Signature::from_bytes(&[0u8; 64])),
        Err(_) => {
            error!("Failed to acquire signing key lock");
            Signature::from_bytes(&[0u8; 64])
        }
    }
}

/// Publish signed vote to gossip topic
fn publish_vote(
    swarm: &mut Swarm<MyBehaviour>,
    topic: &gossipsub::IdentTopic,
    signed_vote: &SignedVote,
) {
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
}
