//! FHE Consensus Integration
//!
//! Integración de votos encriptados con el sistema de consenso
//! Permite anonimato de validators en el proceso de consenso

use std::sync::Arc;
use libp2p::{Swarm, PeerId};
use libp2p::gossipsub::IdentTopic;
use aya::Ebpf;
use tracing::{info, warn};

use crate::config::node::{NodeState, Vote, SignedVote, Block};
use crate::crypto::{
    FheEngine, EncryptedVote, FheEncryptor, FheDecryptor,
    EncryptedSignature, EncryptedSigMetadata
};
use crate::p2p::gossip::{FHEGossipsub, P2PMessage};

/// Consensus con FHE - Votos Anónimos
pub struct FHEConsensus {
    /// FHE Engine
    engine: FheEngine,
    /// Encryptor
    encryptor: FheEncryptor,
    /// Decryptor
    decryptor: FheDecryptor,
    /// Gossipsub con FHE
    gossip: FHEGossipsub,
}

impl FHEConsensus {
    /// Create new FHEConsensus
    pub fn new(engine: FheEngine, topic: IdentTopic) -> Self {
        let encryptor = FheEncryptor::new(engine.clone());
        let decryptor = FheDecryptor::new(engine.clone());
        let gossip = FHEGossipsub::new(engine.clone(), topic);
        
        Self {
            engine,
            encryptor,
            decryptor,
            gossip,
        }
    }
    
    /// Get reference to FHE engine
    pub fn engine(&self) -> &FheEngine {
        &self.engine
    }
    
    /// Get reference to gossipsub
    pub fn gossip(&self) -> &FHEGossipsub {
        &self.gossip
    }
    
    /// Get mutable reference to gossipsub
    pub fn gossip_mut(&mut self) -> &mut FHEGossipsub {
        &mut self.gossip
    }
    
    /// Create and encrypt vote for consensus
    pub fn create_and_encrypt_vote(
        &self,
        tx_id: String,
        voter_id: String,
        validator_id: String,
    ) -> Result<EncryptedVote, crypto::FheError> {
        // Create vote
        let vote = Vote::new(tx_id.clone(), voter_id.clone(), validator_id.clone());
        
        // Encrypt vote
        self.encryptor.encrypt_vote(&vote)
    }
    
    /// Encrypt and broadcast vote to gossipsub
    pub fn broadcast_encrypted_vote(
        &mut self,
        tx_id: String,
        voter_id: String,
        validator_id: String,
        nonce: u64,
    ) -> Result<(), gossipsub::Error> {
        // Create encrypted vote
        let encrypted_vote = self.create_and_encrypt_vote(tx_id, voter_id, validator_id)?;
        
        // Create P2P message with vote type
        let payload = serde_json::to_vec(&encrypted_vote)
            .map_err(|e| gossipsub::Error::InvalidMessage(e.to_string()))?;
        
        // Publish to gossipsub
        self.gossip.gossipsub_mut().publish(self.gossip.topic().clone(), payload)
    }
    
    /// Decrypt and validate vote from gossipsub message
    pub fn decrypt_and_validate_vote(
        &mut self,
        msg: libp2p::gossipsub::Message,
    ) -> Result<(Vote, PeerId), Box<dyn std::error::Error>> {
        // Deserialize encrypted vote
        let encrypted_vote: EncryptedVote = serde_json::from_slice(&msg.data)
            .map_err(|e| format!("Failed to deserialize encrypted vote: {}", e))?;
        
        // Decrypt vote
        let vote = self.decryptor.decrypt_vote(&encrypted_vote)?;
        
        // Return decrypted vote and source peer
        Ok((vote, *msg.source.as_ref().ok_or("No source peer")?))
    }
    
    /// Encrypt and broadcast block proposal
    pub fn broadcast_encrypted_block(
        &mut self,
        block: &Block,
        nonce: u64,
    ) -> Result<(), gossipsub::Error> {
        // Create P2P message for block
        let tx_id = block.hash.clone();
        let message = P2PMessage::block(tx_id, block.height);
        
        // Publish encrypted
        self.gossip.publish_encrypted(&message, nonce)
    }
    
    /// Handle received gossip message (vote decryption)
    pub async fn handle_gossip_vote(
        &mut self,
        swarm: &mut Swarm<crate::p2p::behaviour::MyBehaviour>,
        msg: libp2p::gossipsub::Message,
        node_state: &NodeState,
        topic: &IdentTopic,
        ebpf: &mut aya::Ebpf,
    ) {
        // Decrypt vote
        match self.decrypt_and_validate_vote(msg) {
            Ok((vote, peer_id)) => {
                info!(
                    event = "encrypted_vote_decrypted",
                    tx_id = %vote.tx_id,
                    voter = %vote.voter_id,
                    validator = %vote.validator_id,
                    "Encrypted vote decrypted successfully"
                );
                
                // TODO: Validate encrypted vote signature
                // TODO: Count votes for quorum
                // TODO: Verify 2/3 quorum
                
                // For PoC: Broadcast decrypted vote for consensus
                let message = P2PMessage::vote(
                    vote.voter_id,
                    vote.validator_id,
                    vote.tx_id,
                );
                
                let _ = self.gossip.publish_encrypted(&message, 0);
            }
            Err(e) => {
                warn!(
                    event = "encrypted_vote_decryption_failed",
                    error = %e,
                    "Failed to decrypt vote from gossipsub"
                );
            }
        }
    }
}

/// Handler for FHE consensus operations
pub async fn handle_fhe_consensus_round(
    swarm: &mut Swarm<crate::p2p::behaviour::MyBehaviour>,
    consensus: &mut FHEConsensus,
    tx_id: String,
    node_state: &NodeState,
    topic: &IdentTopic,
    ebpf: &mut aya::Ebpf,
) -> Result<Option<Block>, Box<dyn std::error::Error>> {
    info!(
        event = "fhe_consensus_round_start",
        tx_id = %tx_id,
        "FHE Consensus round started"
    );
    
    // TODO: Implement consensus round with encrypted votes
    // TODO: Collect encrypted votes from validators
    // TODO: Verify quorum (2/3) with encrypted votes
    // TODO: Create block when quorum reached
    
    // For PoC: Simulate consensus round
    let _vote = consensus.broadcast_encrypted_vote(
        tx_id.clone(),
        node_state.local_peer_id.clone(),
        node_state.local_peer_id.clone(),
        0,
    );
    
    info!(
        event = "fhe_consensus_round_complete",
        tx_id = %tx_id,
        "FHE Consensus round complete"
    );
    
    Ok(None) // Return block when consensus complete
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_fhe_consensus_creation() {
        let engine = FheEngine::new();
        let topic = IdentTopic::new("test");
        let consensus = FHEConsensus::new(engine, topic);
        assert!(consensus.engine().parameters().degree == 1024);
    }
    
    #[test]
    fn test_encrypt_vote() {
        let engine = FheEngine::new();
        let consensus = FHEConsensus::new(engine, IdentTopic::new("test"));
        
        let result = consensus.create_and_encrypt_vote(
            "tx123".to_string(),
            "voter1".to_string(),
            "validator1".to_string(),
        );
        
        assert!(result.is_ok());
        let encrypted = result.unwrap();
        assert!(!encrypted.tx_id.data.is_empty());
        assert!(!encrypted.voter_id.data.is_empty());
    }
}
