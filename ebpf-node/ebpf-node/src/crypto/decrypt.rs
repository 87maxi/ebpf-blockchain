//! FHE Decryption Module
//!
//! Provides decryption utilities for FHE operations

use crate::crypto::fhe::{FheEngine, FheError};
use crate::crypto::types::{EncryptedP2PMessage, EncryptedVote, EncryptedString, EncryptedPayload, EncryptedUint64, EncryptedSignature, EncryptedSigMetadata};
use crate::p2p::gossip::P2PMessage;
use crate::config::node::Vote;
use serde::{Serialize, Deserialize};

/// FHE Decryptor
pub struct FheDecryptor {
    engine: FheEngine,
}

impl FheDecryptor {
    pub fn new(engine: FheEngine) -> Self {
        Self { engine }
    }

    /// Decrypt P2P message
    pub fn decrypt_p2p_message(
        &self,
        encrypted: &EncryptedP2PMessage,
    ) -> Result<P2PMessage, FheError> {
        let decrypted_type = self.engine.decrypt(&encrypted.message_type.data)?;
        let decrypted_data = self.engine.decrypt(&encrypted.data.data)?;

        let type_str = String::from_utf8(decrypted_type)
            .map_err(|_| FheError::DecryptionFailed)?;

        // Extract message type from encrypted data (PoC: determine from content)
        let message_type = if type_str == "tx_proposal" {
            0
        } else if type_str == "vote" {
            1
        } else if type_str == "block" {
            2
        } else {
            1 // Default
        };

        Ok(P2PMessage {
            message_type,
            type_str,
            data: decrypted_data,
        })
    }

    /// Decrypt Vote for consensus
    pub fn decrypt_vote(
        &self,
        encrypted: &EncryptedVote,
    ) -> Result<Vote, FheError> {
        let decrypted_tx_id = self.engine.decrypt(&encrypted.tx_id.data)?;
        let decrypted_voter_id = self.engine.decrypt(&encrypted.voter_id.data)?;
        let decrypted_validator_id = self.engine.decrypt(&encrypted.validator_id.data)?;

        let tx_id = String::from_utf8(decrypted_tx_id)
            .map_err(|_| FheError::DecryptionFailed)?;
        let voter_id = String::from_utf8(decrypted_voter_id)
            .map_err(|_| FheError::DecryptionFailed)?;
        let validator_id = String::from_utf8(decrypted_validator_id)
            .map_err(|_| FheError::DecryptionFailed)?;

        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        Ok(Vote {
            tx_id,
            voter_id,
            validator_id,
            timestamp,
        })
    }

    /// Decrypt arbitrary data
    pub fn decrypt_data(&self, data: &[u8]) -> Result<Vec<u8>, FheError> {
        self.engine.decrypt(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::p2p::gossip::P2PMessage;
    use crate::crypto::encrypt::FheEncryptor;

    #[test]
    fn test_decryptor_creation() {
        let engine = FheEngine::new();
        let decryptor = FheDecryptor::new(engine);
        assert!(decryptor.engine.parameters().degree == 1024);
    }

    #[test]
    fn test_encrypt_decrypt_cycle() {
        let engine = FheEngine::new();
        let encryptor = FheEncryptor::new(engine.clone());
        let decryptor = FheDecryptor::new(engine);

        let message = P2PMessage::new(1, "test".to_string(), vec![1, 2, 3]);
        let encrypted = encryptor.encrypt_p2p_message(&message, 42).unwrap();
        let decrypted = decryptor.decrypt_p2p_message(&encrypted).unwrap();

        assert_eq!(decrypted.type_str, "test");
    }
}
