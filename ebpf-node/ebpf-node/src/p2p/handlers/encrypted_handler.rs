//! Encrypted message handler module
//! Handles FHE-encrypted votes and messages

use std::sync::Arc;

use aya::Ebpf;
use libp2p::{gossipsub, swarm::Swarm, PeerId};
use tracing::{error, info};

use crate::config::node::NodeState;
use crate::metrics::prometheus::*;
use crate::p2p::behaviour::MyBehaviour;

/// Handle FHE-encrypted messages
pub async fn handle_encrypted_message(
    swarm: &mut Swarm<MyBehaviour>,
    message: gossipsub::Message,
    propagation_source: PeerId,
    node_state: &NodeState,
    topic: &gossipsub::IdentTopic,
) {
    FHE_ENCRYPTED_MESSAGES_RECEIVED.inc();

    info!(
        event = "encrypted_message_received",
        sender = %propagation_source,
        "FHE-encrypted message received"
    );

    // Decrypt using FHEConsensus
    let mut fhe_consensus = node_state.fhe_consensus.lock().unwrap();

    match fhe_consensus.decrypt_and_validate_vote(message) {
        Ok((decrypted_vote, _source_peer)) => {
            info!(
                event = "encrypted_vote_decrypted",
                voter = %decrypted_vote.voter_id,
                tx_id = %decrypted_vote.tx_id,
                "Encrypted vote decrypted successfully"
            );

            // Handle decrypted vote (same as regular vote but with decrypted voter_id)
            super::vote_handler::handle_vote(
                swarm,
                decrypted_vote.tx_id,
                decrypted_vote.voter_id,
                propagation_source,
                node_state,
                topic,
            )
            .await;
        }
        Err(e) => {
            error!(
                event = "encrypted_vote_decryption_failed",
                sender = %propagation_source,
                error = %e,
                "Failed to decrypt encrypted vote"
            );
            FHE_ENCRYPTED_MESSAGES_REJECTED.inc();
        }
    }
}
