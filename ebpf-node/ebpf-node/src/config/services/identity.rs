//! NodeIdentity Service
//!
//! Manages the node's cryptographic identity and keys.
//! Provides authenticated identity for P2P communication and signing.

use std::sync::Arc;

use ed25519_dalek::{SigningKey, VerifyingKey};
use libp2p::PeerId;

use crate::config::types::ValidatorId;

/// NodeIdentity Service
///
/// Manages the node's cryptographic identity including:
/// - Peer ID for P2P networking
/// - Signing key for transaction/block signing
/// - Verifying key for signature verification
///
/// This service ensures that the node has a valid, persistent identity.
#[derive(Debug, Clone)]
pub struct NodeIdentity {
    /// Unique identifier for this node in the P2P network
    pub peer_id: ValidatorId,
    /// Signing key for cryptographic operations
    pub signing_key: Arc<SigningKey>,
    /// Verifying key for signature verification
    pub verifying_key: Arc<VerifyingKey>,
}

impl NodeIdentity {
    /// Create new NodeIdentity from libp2p keypair
    pub fn from_keypair(keypair: &libp2p::identity::Keypair) -> Self {
        let keypair_bytes = keypair.to_bytes();
        let mut private_key_bytes = [0u8; 32];
        private_key_bytes.copy_from_slice(&keypair_bytes[..32]);

        let signing_key = Arc::new(SigningKey::from_bytes(&private_key_bytes));
        let verifying_key = Arc::new(VerifyingKey::from(&*signing_key));
        let peer_id = ValidatorId::from_peer_id(*keypair.public().as_peer_id());

        Self {
            peer_id,
            signing_key,
            verifying_key,
        }
    }

    /// Create NodeIdentity from persisted key bytes
    pub fn from_persisted_key(persisted_key: &[u8; 32]) -> Self {
        let signing_key = Arc::new(SigningKey::from_bytes(persisted_key));
        let verifying_key = Arc::new(VerifyingKey::from(&*signing_key));
        let peer_id = ValidatorId::from_peer_id(libp2p::PeerId::from_public_key(
            &signing_key.verifying_key(),
        ));

        Self {
            peer_id,
            signing_key,
            verifying_key,
        }
    }

    /// Get the node's PeerId
    pub fn as_peer_id(&self) -> &ValidatorId {
        &self.peer_id
    }

    /// Sign data with the node's private key
    pub fn sign(&self, message: &[u8]) -> ed25519_dalek::Signature {
        self.signing_key.sign(message)
    }

    /// Verify a signature against the node's public key
    pub fn verify(&self, message: &[u8], signature: &ed25519_dalek::Signature) -> bool {
        self.verifying_key.verify(message, signature).is_ok()
    }

    /// Check if this node is the proposer (by matching peer_id)
    pub fn is_proposer(&self, proposer_id: &ValidatorId) -> bool {
        *self.peer_id.as_peer_id() == *proposer_id.as_peer_id()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_node_identity_creation() {
        let keypair = libp2p::identity::ed25519::Keypair::generate();
        let identity = NodeIdentity::from_keypair(&keypair);

        assert_eq!(
            identity.peer_id.to_base58(),
            keypair.public().to_peer_id().to_base58()
        );
    }

    #[test]
    fn test_node_identity_signing() {
        let keypair = libp2p::identity::ed25519::Keypair::generate();
        let identity = NodeIdentity::from_keypair(&keypair);

        let message = b"test message";
        let signature = identity.sign(message);

        assert!(identity.verify(message, &signature));
        assert!(!identity.verify(b"different message", &signature));
    }

    #[test]
    fn test_node_identity_is_proposer() {
        let keypair = libp2p::identity::ed25519::Keypair::generate();
        let identity = NodeIdentity::from_keypair(&keypair);

        assert!(identity.is_proposer(identity.peer_id.as_peer_id()));

        let other_peer = ValidatorId::from_peer_id(libp2p::PeerId::random());
        assert!(!identity.is_proposer(other_peer.as_peer_id()));
    }
}
