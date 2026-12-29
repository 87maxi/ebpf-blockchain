//! ConsensusCoordinator Service
//!
//! Manages consensus-related operations:
//! - Validator set management
//! - Proposer rotation
//! - FHE consensus coordination

use std::sync::{Arc, Mutex, RwLock};

use libp2p::PeerId;

use crate::{config::types::ValidatorId, p2p::fhe_consensus::FHEConsensus};

/// ConsensusCoordinator Service
///
/// Coordinates consensus operations with:
/// - Validator set with read-write locking for concurrency
/// - Atomic proposer rotation index (lock-free)
/// - FHE consensus handle for encrypted voting
#[derive(Debug)]
pub struct ConsensusCoordinator {
    /// Validator peers with read-write lock for concurrent access
    pub validator_peers: Arc<RwLock<Vec<ValidatorId>>>,
    /// Proposer rotation index (atomic, lock-free)
    pub proposer_rotation_index: std::sync::atomic::AtomicU64,
    /// FHE consensus engine
    pub fhe_consensus: Arc<Mutex<FHEConsensus>>,
}

impl ConsensusCoordinator {
    /// Create new ConsensusCoordinator
    pub fn new(fhe_consensus: FHEConsensus) -> Self {
        Self {
            validator_peers: Arc::new(RwLock::new(Vec::new())),
            proposer_rotation_index: std::sync::atomic::AtomicU64::new(0),
            fhe_consensus: Arc::new(Mutex::new(fhe_consensus)),
        }
    }

    /// Get next proposer using round-robin (lock-free index)
    pub fn get_next_proposer(&self) -> Option<ValidatorId> {
        let idx = self
            .proposer_rotation_index
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        let validators = self.validator_peers.read().unwrap();
        if validators.is_empty() {
            return None;
        }
        Some(validators[(idx as usize) % validators.len()])
    }

    /// Register a new validator
    pub fn register_validator(&self, validator: ValidatorId) {
        let mut validators = self.validator_peers.write().unwrap();
        if !validators.contains(&validator) {
            validators.push(validator);
        }
    }

    /// Get validator count
    pub fn get_validator_count(&self) -> usize {
        self.validator_peers.read().unwrap().len()
    }

    /// Get all validators
    pub fn get_validators(&self) -> Vec<ValidatorId> {
        self.validator_peers.read().unwrap().clone()
    }

    /// Get current proposer without rotation
    pub fn get_current_proposer(&self) -> Option<ValidatorId> {
        let idx = self
            .proposer_rotation_index
            .load(std::sync::atomic::Ordering::Relaxed);
        let validators = self.validator_peers.read().unwrap();
        if validators.is_empty() {
            return None;
        }
        Some(validators[(idx as usize) % validators.len()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_consensus_coordinator_creation() {
        let consensus = FHEConsensus::new(
            crate::crypto::FheEngine::new(),
            libp2p::gossipsub::IdentTopic::new("test"),
        );
        let coordinator = ConsensusCoordinator::new(consensus);

        assert_eq!(coordinator.get_validator_count(), 0);
    }

    #[test]
    fn test_register_validator() {
        let consensus = FHEConsensus::new(
            crate::crypto::FheEngine::new(),
            libp2p::gossipsub::IdentTopic::new("test"),
        );
        let coordinator = ConsensusCoordinator::new(consensus);

        let validator = ValidatorId::from_peer_id(PeerId::random());
        coordinator.register_validator(validator);

        assert_eq!(coordinator.get_validator_count(), 1);
        assert!(coordinator.get_validators().contains(&validator));
    }

    #[test]
    fn test_proposer_rotation() {
        let consensus = FHEConsensus::new(
            crate::crypto::FheEngine::new(),
            libp2p::gossipsub::IdentTopic::new("test"),
        );
        let coordinator = ConsensusCoordinator::new(consensus);

        let v1 = ValidatorId::from_peer_id(PeerId::random());
        let v2 = ValidatorId::from_peer_id(PeerId::random());
        let v3 = ValidatorId::from_peer_id(PeerId::random());

        coordinator.register_validator(v1);
        coordinator.register_validator(v2);
        coordinator.register_validator(v3);

        // Get multiple proposers (should rotate)
        let p1 = coordinator.get_next_proposer().unwrap();
        let p2 = coordinator.get_next_proposer().unwrap();
        let p3 = coordinator.get_next_proposer().unwrap();

        assert_ne!(p1, p2);
        assert_ne!(p2, p3);
        assert_ne!(p1, p3);
    }
}
