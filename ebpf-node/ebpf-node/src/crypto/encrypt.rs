//! FHE Encryption Module
//!
//! Provides encryption utilities for FHE operations

use crate::crypto::fhe::{FheEngine, FheError};
use crate::crypto::types::{EncryptedP2PMessage, EncryptedVote, EncryptedString, EncryptedPayload, EncryptedUint64};
use serde::{Serialize, Deserialize};

/// FHE Encryptor
pub struct FheEncryptor {
    engine: FheEngine,
}

impl FheEncryptor {
    pub fn new(engine: FheEngine) -> Self {
        Self { engine }
    }
    
    /// Encrypt P2P message
    pub fn encrypt_p2p_message(
        &self,
        message: &P2PMessage,
        nonce: u64,
    ) -> Result<EncryptedP2PMessage, FheError> {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        
        let encrypted_type = self.engine.encrypt(message.type_str.as_bytes())?;
        let encrypted_data = self.engine.encrypt(&message.data)?;
        
        Ok(EncryptedP2PMessage {
            message_type: EncryptedString {
                length: message.type_str.len(),
                data: encrypted_type,
                iv: [0u8; 16],
            },
            data: EncryptedPayload {
                size: message.data.len(),
                data: encrypted_data,
            },
            sender_nonce: nonce,
            timestamp,
        })
    }
    
    /// Encrypt Vote for consensus
    pub fn encrypt_vote(
        &self,
        vote: &Vote,
    ) -> Result<EncryptedVote, FheError> {
        let encrypted_tx_id = self.engine.encrypt(vote.tx_id.as_bytes())?;
        let encrypted_voter_id = self.engine.encrypt(vote.voter_id.as_bytes())?;
        let encrypted_validator_id = self.engine.encrypt(vote.validator_id.as_bytes())?;
        
        Ok(EncryptedVote {
            tx_id: EncryptedString {
                length: vote.tx_id.len(),
                data: encrypted_tx_id,
                iv: [0u8; 16],
            },
            voter_id: EncryptedString {
                length: vote.voter_id.len(),
                data: encrypted_voter_id,
                iv: [0u8; 16],
            },
            validator_id: EncryptedString {
                length: vote.validator_id.len(),
                data: encrypted_validator_id,
                iv: [0u8; 16],
            },
            timestamp: EncryptedUint64 {
                ciphertext: vec![],
                nonce: 0,
            },
            signature: EncryptedSignature::new(),
        })
    }
    
    /// Encrypt arbitrary data
    pub fn encrypt_data(&self, data: &[u8]) -> Result<Vec<u8>, FheError> {
        self.engine.encrypt(data)
    }
}

// Simple P2P message structure for PoC
#[derive(Clone, Serialize, Deserialize)]
pub struct P2PMessage {
    pub message_type: u8,
    pub type_str: String,
    pub data: Vec<u8>,
}

impl P2PMessage {
    pub fn new(message_type: u8, type_str: String, data: Vec<u8>) -> Self {
        Self {
            message_type,
            type_str,
            data,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_encryptor_creation() {
        let engine = FheEngine::new();
        let encryptor = FheEncryptor::new(engine);
        assert!(encryptor.engine.parameters().degree == 1024);
    }
    
    #[test]
    fn test_encrypt_p2p_message() {
        let engine = FheEngine::new();
        let encryptor = FheEncryptor::new(engine);
        
        let message = P2PMessage::new(1, "test".to_string(), vec![1, 2, 3]);
        let result = encryptor.encrypt_p2p_message(&message, 42);
        
        assert!(result.is_ok());
        let encrypted = result.unwrap();
        assert_eq!(encrypted.sender_nonce, 42);
    }
}
