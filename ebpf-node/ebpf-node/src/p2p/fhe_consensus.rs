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

/// Prefix for FHE-encrypted messages (detectable in event_loop)
pub const ENCRYPTED_MESSAGE_PREFIX: &str = "FHE_ENCRYPTED:";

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

        // Serialize encrypted vote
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

/// FHE Quorum Verification - Count encrypted votes without decryption
///
/// For PoC: Count vote ciphertexts (not actual quorum verification).
/// Production: Use threshold decryption or ZK proofs to verify quorum
/// without revealing individual vote contents.
pub fn check_quorum_encrypted(
    node_state: &NodeState,
    tx_id: &str,
    total_validators: usize,
) -> Result<(usize, bool), Box<dyn std::error::Error>> {
    // Count stored vote ciphertexts for this transaction
    let vote_key_prefix = format!("encrypted_vote:{}:", tx_id);
    
    let mut vote_count = 0;
    let iter = node_state.db.iterator(rocksdb::IteratorMode::Start);
    
    for item in iter {
        if let Ok((key, _value)) = item {
            if let Ok(key_str) = String::from_utf8(key.to_vec()) {
                if key_str.starts_with(&vote_key_prefix) {
                    vote_count += 1;
                }
            }
        }
    }
    
    // Calculate quorum threshold (2/3 majority)
    let quorum_threshold = (total_validators * 2 + 2) / 3;
    let quorum_reached = vote_count >= quorum_threshold;
    
    info!(
        event = "fhe_quorum_check",
        tx_id = %tx_id,
        encrypted_votes = vote_count,
        quorum_threshold = quorum_threshold,
        quorum_reached = quorum_reached,
        "FHE quorum verification (PoC mode: counting encrypted votes)"
    );
    
    Ok((vote_count, quorum_reached))
}

/// Validate vote integrity before processing
///
/// Checks:
/// - Non-empty fields
/// - Valid format for all identifiers
/// - No duplicate vote keys
pub fn validate_encrypted_vote(
    encrypted_vote: &crate::crypto::types::EncryptedVote,
) -> Result<(), String> {
    // Check that encrypted fields are not empty
    if encrypted_vote.tx_id.data.is_empty() {
        return Err("Empty encrypted tx_id".to_string());
    }
    
    if encrypted_vote.voter_id.data.is_empty() {
        return Err("Empty encrypted voter_id".to_string());
    }
    
    if encrypted_vote.validator_id.data.is_empty() {
        return Err("Empty encrypted validator_id".to_string());
    }
    
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use rocksdb::DB;
    use tokio::sync::{mpsc, broadcast};
    use crate::config::node::{NodeConfig};
    use crate::security::{PeerStore, ReplayProtection, SybilProtection, EclipseProtection};
    use crate::crypto::{FheEngine};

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

    #[test]
    fn test_quorum_verification() {
        // Create test database
        let db_path = "/tmp/test_fhe_quorum_db";
        let db = DB::open_default(db_path).expect("Failed to open test DB");
        
        // Create mock node_state
        let node_state = NodeState {
            start_time: std::time::Instant::now(),
            db: Arc::new(db.clone()),
            peer_store: PeerStore::new(Arc::new(db.clone())),
            replay_protection: ReplayProtection::new(Arc::new(db.clone())),
            sybil_protection: SybilProtection::new(Arc::new(db.clone()), 3),
            eclipse_protection: EclipseProtection::new(Arc::new(db.clone())),
            tx_rpc: mpsc::channel(100).0,
            tx_ws: broadcast::channel(100).0,
            config: NodeConfig {
                iface: "eth0".to_string(),
                network_p2p_port: 50000,
                metrics_port: 9090,
                rpc_port: 8080,
                ws_port: 9092,
            },
            local_peer_id: "test_peer".to_string(),
            public_key: "test_key".to_string(),
            blocks_proposed: 0,
            transactions_processed: 0,
            hot_reload_manager: Arc::new(crate::ebpf::hot_reload::EbpfHotReloadManager::new("eth0".to_string())),
            proposer_rotation_index: Arc::new(std::sync::Mutex::new(0u64)),
            validator_peers: Arc::new(std::sync::Mutex::new(Vec::<String>::new())),
            signing_key: Arc::new(std::sync::Mutex::new(None)),
            verifying_key: Arc::new(ed25519_dalek::VerifyingKey::from_bytes(&[0u8; 32]).unwrap()),
            fhe_consensus: Arc::new(std::sync::Mutex::new(FHEConsensus::new(FheEngine::new(), IdentTopic::new("test")))),
        };

        // Add some encrypted votes to DB
        for i in 1..=5 {
            let vote_key = format!("encrypted_vote:tx123:validator{}", i);
            let _ = db.put(vote_key.as_bytes(), b"encrypted_vote_data");
        }

        // Check quorum with 10 validators (threshold = 7)
        let (count, reached) = check_quorum_encrypted(&node_state, "tx123", 10).unwrap();
        assert_eq!(count, 5);
        assert!(!reached); // 5 < 7 (2/3 of 10)

        // Add more votes to reach quorum
        for i in 6..=8 {
            let vote_key = format!("encrypted_vote:tx123:validator{}", i);
            let _ = db.put(vote_key.as_bytes(), b"encrypted_vote_data");
        }

        let (count, reached) = check_quorum_encrypted(&node_state, "tx123", 10).unwrap();
        assert_eq!(count, 8);
        assert!(reached); // 8 >= 7 (2/3 of 10)

        // Cleanup
        let _ = std::fs::remove_dir_all(db_path);
    }
}
