//! FHE Decryption Module
//!
//! Provides decryption utilities for FHE operations

use crate::crypto::fhe::{FheEngine, FheError};
use crate::crypto::types::{EncryptedP2PMessage, EncryptedVote, EncryptedString, EncryptedPayload, EncryptedUint64, EncryptedSignature, EncryptedSigMetadata};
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
        
        Ok(P2PMessage {
            message_type: 1, // Placeholder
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
        
        Ok(Vote {
            tx_id,
            voter_id,
            validator_id,
            timestamp: 0, // Placeholder
        })
    }
    
    /// Decrypt arbitrary data
    pub fn decrypt_data(&self, data: &[u8]) -> Result<Vec<u8>, FheError> {
        self.engine.decrypt(data)
    }
}

// Simple Vote structure for PoC
#[derive(Clone, Serialize, Deserialize)]
pub struct Vote {
    pub tx_id: String,
    pub voter_id: String,
    pub validator_id: String,
    pub timestamp: u64,
}

impl Vote {
    pub fn new(tx_id: String, voter_id: String, validator_id: String) -> Self {
        Self {
            tx_id,
            voter_id,
            validator_id,
            timestamp: 0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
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
