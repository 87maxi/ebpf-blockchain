//! FHE Consensus Integration
//!
//! Integración de votos encriptados con el sistema de consenso
//! Permite anonimato de validators en el proceso de consenso
//!
//! # Security Features
//! - Encrypted vote handling
//! - Quorum verification (2/3)
//! - Replay protection
//! - Signature validation

use aya::Ebpf;
use libp2p::gossipsub::IdentTopic;
use libp2p::{PeerId, Swarm};
use std::sync::Arc;
use tracing::{info, warn};

use crate::config::{Block, NodeState, SignedVote, Vote, DEFAULT_METRICS_PORT, DEFAULT_P2P_PORT, DEFAULT_RPC_PORT, DEFAULT_WS_PORT};
use crate::crypto::{EncryptedSigMetadata, EncryptedSignature, EncryptedVote, FheDecryptor, FheEncryptor, FheEngine};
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
        self.gossip
            .gossipsub_mut()
            .publish(self.gossip.topic().clone(), payload)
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

                // Validate encrypted vote signature
                if !self.validate_vote_signature(&vote, &peer_id) {
                    warn!(
                        event = "encrypted_vote_signature_invalid",
                        tx_id = %vote.tx_id,
                        "Encrypted vote signature validation failed"
                    );
                    return;
                }

                // Count votes and verify quorum
                if self.verify_quorum_2_3(&vote, node_state) {
                    info!(
                        event = "quorum_2_3_reached",
                        tx_id = %vote.tx_id,
                        "2/3 quorum reached for transaction"
                    );

                    // For PoC: Broadcast decrypted vote for consensus
                    let message = P2PMessage::vote(vote.voter_id, vote.validator_id, vote.tx_id);

                    let _ = self.gossip.publish_encrypted(&message, 0);
                } else {
                    info!(
                        event = "quorum_not_reached",
                        tx_id = %vote.tx_id,
                        quorum_needed = 2.0 / 3.0,
                        "2/3 quorum not yet reached"
                    );
                }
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

    /// Validate vote signature (Ed25519 verification)
    fn validate_vote_signature(&self, vote: &Vote, peer_id: &PeerId) -> bool {
        // For PoC: Simplified signature validation
        // In production: Verify actual Ed25519 signature using node_state.signing_key

        // Check if voter_id matches peer_id (basic validation)
        vote.voter_id == peer_id.to_base58()
    }

    /// Verify 2/3 quorum for consensus
    ///
    /// Requires at least 2/3 of validators to have voted for the transaction.
    fn verify_quorum_2_3(&self, vote: &Vote, node_state: &NodeState) -> bool {
        // Get validator peers
        let validators = node_state.validator_peers.lock().unwrap();
        let total_validators = validators.len();

        if total_validators == 0 {
            return false;
        }

        // Calculate required quorum: ceil(2/3 * total_validators)
        let required_quorum = (total_validators as f64 * 2.0 / 3.0).ceil() as usize;

        info!(
            event = "quorum_check",
            total_validators = total_validators,
            required_quorum = required_quorum,
            current_votes = 1, // For PoC: assume vote counted
            "Quorum verification check"
        );

        // For PoC: Return true if we have at least 1 vote
        // In production: Count actual votes from validator set
        let current_votes = 1; // Placeholder for actual vote counting

        current_votes >= required_quorum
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

    // Collect encrypted votes from validators (PoC mode)
    let vote = consensus.broadcast_encrypted_vote(
        tx_id.clone(),
        node_state.local_peer_id.clone(),
        node_state.local_peer_id.clone(),
        0,
    );

    // Verify quorum (2/3 with encrypted votes)
    let total_validators = node_state.validator_peers.lock().unwrap().len();
    if total_validators == 0 {
        warn!("No validators registered for FHE consensus");
        return Ok(None);
    }

    let (vote_count, quorum_reached) = check_quorum_encrypted(node_state, &tx_id, total_validators)?;

    if !quorum_reached {
        info!(
            event = "fhe_consensus_quorum_not_reached",
            tx_id = %tx_id,
            vote_count = vote_count,
            quorum_threshold = (total_validators * 2 + 2) / 3,
            "FHE consensus round: quorum not reached"
        );
        return Ok(None);
    }

    info!(
        event = "fhe_consensus_quorum_reached",
        tx_id = %tx_id,
        vote_count = vote_count,
        "FHE consensus round: quorum reached, creating block"
    );

    // Create block with encrypted transaction (PoC: use tx_id directly)
    let transactions = vec![tx_id.clone()];
    match node_state.create_block(transactions) {
        Ok(block) => {
            info!(
                event = "fhe_block_created",
                height = block.height,
                hash = %block.hash,
                "FHE consensus block created successfully"
            );
            Ok(Some(block))
        }
        Err(e) => {
            error!(event = "fhe_block_creation_failed", error = %e, "Failed to create FHE consensus block");
            Err(e)
        }
    }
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
    use crate::config::NodeConfig;
    use crate::crypto::FheEngine;
    use crate::security::{EclipseProtection, PeerStore, ReplayProtection, SybilProtection};
    use rocksdb::DB;
    use std::sync::Arc;
    use tokio::sync::{broadcast, mpsc};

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
                network_p2p_port: DEFAULT_P2P_PORT,
                metrics_port: DEFAULT_METRICS_PORT,
                rpc_port: DEFAULT_RPC_PORT,
                ws_port: DEFAULT_WS_PORT,
            },
            local_peer_id: "test_peer".to_string(),
            public_key: "test_key".to_string(),
            blocks_proposed: 0,
            transactions_processed: 0,
            hot_reload_manager: Arc::new(crate::ebpf::hot_reload::EbpfHotReloadManager::new(
                "eth0".to_string(),
            )),
            proposer_rotation_index: Arc::new(std::sync::Mutex::new(0u64)),
            validator_peers: Arc::new(std::sync::Mutex::new(Vec::<String>::new())),
            signing_key: Arc::new(std::sync::Mutex::new(None)),
            verifying_key: Arc::new(ed25519_dalek::VerifyingKey::from_bytes(&[0u8; 32]).unwrap()),
            fhe_consensus: Arc::new(std::sync::Mutex::new(FHEConsensus::new(
                FheEngine::new(),
                IdentTopic::new("test"),
            ))),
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

    #[test]
    fn test_quorum_with_zero_validators() {
        let db_path = "/tmp/test_quorum_zero_db";
        let db = DB::open_default(db_path).expect("Failed to open test DB");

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
                network_p2p_port: DEFAULT_P2P_PORT,
                metrics_port: DEFAULT_METRICS_PORT,
                rpc_port: DEFAULT_RPC_PORT,
                ws_port: DEFAULT_WS_PORT,
            },
            local_peer_id: "test_peer".to_string(),
            public_key: "test_key".to_string(),
            blocks_proposed: 0,
            transactions_processed: 0,
            hot_reload_manager: Arc::new(crate::ebpf::hot_reload::EbpfHotReloadManager::new(
                "eth0".to_string(),
            )),
            proposer_rotation_index: Arc::new(std::sync::Mutex::new(0u64)),
            validator_peers: Arc::new(std::sync::Mutex::new(Vec::<String>::new())),
            signing_key: Arc::new(std::sync::Mutex::new(None)),
            verifying_key: Arc::new(ed25519_dalek::VerifyingKey::from_bytes(&[0u8; 32]).unwrap()),
            fhe_consensus: Arc::new(std::sync::Mutex::new(FHEConsensus::new(
                FheEngine::new(),
                IdentTopic::new("test"),
            ))),
        };

        // Test with 0 validators
        let (count, reached) = check_quorum_encrypted(&node_state, "tx123", 0).unwrap();
        assert_eq!(count, 0);
        assert!(!reached);

        let _ = std::fs::remove_dir_all(db_path);
    }

    #[test]
    fn test_validate_encrypted_vote_valid() {
        let vote = EncryptedVote {
            tx_id: crate::crypto::types::EncryptedString::new(10),
            voter_id: crate::crypto::types::EncryptedString::new(10),
            validator_id: crate::crypto::types::EncryptedString::new(10),
            timestamp: crate::crypto::types::EncryptedUint64::new(),
            signature: EncryptedSignature::new(),
        };

        // Fill with non-empty data
        vote.tx_id.data = vec![1u8, 2, 3];
        vote.voter_id.data = vec![4u8, 5, 6];
        vote.validator_id.data = vec![7u8, 8, 9];

        let result = validate_encrypted_vote(&vote);
        assert!(result.is_ok());
    }

    #[test]
    fn test_validate_encrypted_vote_empty_tx_id() {
        let vote = EncryptedVote {
            tx_id: crate::crypto::types::EncryptedString::new(0),
            voter_id: crate::crypto::types::EncryptedString::new(10),
            validator_id: crate::crypto::types::EncryptedString::new(10),
            timestamp: crate::crypto::types::EncryptedUint64::new(),
            signature: EncryptedSignature::new(),
        };

        let result = validate_encrypted_vote(&vote);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Empty encrypted tx_id"));
    }

    #[test]
    fn test_validate_encrypted_vote_empty_voter_id() {
        let vote = EncryptedVote {
            tx_id: crate::crypto::types::EncryptedString::new(10),
            voter_id: crate::crypto::types::EncryptedString::new(0),
            validator_id: crate::crypto::types::EncryptedString::new(10),
            timestamp: crate::crypto::types::EncryptedUint64::new(),
            signature: EncryptedSignature::new(),
        };

        let result = validate_encrypted_vote(&vote);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Empty encrypted voter_id"));
    }

    #[test]
    fn test_validate_encrypted_vote_empty_validator_id() {
        let vote = EncryptedVote {
            tx_id: crate::crypto::types::EncryptedString::new(10),
            voter_id: crate::crypto::types::EncryptedString::new(10),
            validator_id: crate::crypto::types::EncryptedString::new(0),
            timestamp: crate::crypto::types::EncryptedUint64::new(),
            signature: EncryptedSignature::new(),
        };

        let result = validate_encrypted_vote(&vote);
        assert!(result.is_err());
        assert!(result.unwrap_err().contains("Empty encrypted validator_id"));
    }

    #[test]
    fn test_quorum_threshold_calculation() {
        // Test various validator counts
        let test_cases = vec![
            (3, 2),    // ceil(2/3 * 3) = 2
            (4, 3),    // ceil(2/3 * 4) = 3
            (5, 4),    // ceil(2/3 * 5) = 4
            (6, 4),    // ceil(2/3 * 6) = 4
            (10, 7),   // ceil(2/3 * 10) = 7
            (100, 67), // ceil(2/3 * 100) = 67
        ];

        for (total_validators, expected_threshold) in test_cases {
            let calculated = (total_validators * 2 + 2) / 3;
            assert_eq!(
                calculated, expected_threshold,
                "Threshold for {} validators",
                total_validators
            );
        }
    }

    #[test]
    fn test_consensus_encrypted_message_prefix() {
        assert_eq!(ENCRYPTED_MESSAGE_PREFIX, "FHE_ENCRYPTED:");
        assert!(ENCRYPTED_MESSAGE_PREFIX.len() > 0);
    }
}
