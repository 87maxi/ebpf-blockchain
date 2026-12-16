//! Encrypted Data Types - Investigación P2P
//!
//! Tipos de datos encriptados para privacidad en mensajes P2P y consenso

use serde::{Deserialize, Serialize};

/// Encrypted String (variable length)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncryptedString {
    /// Length of original plaintext
    pub length: usize,
    /// Encrypted data bytes
    pub data: Vec<u8>,
    /// IV for encryption (16 bytes AES)
    pub iv: [u8; 16],
}

impl EncryptedString {
    pub fn new(length: usize) -> Self {
        Self {
            length,
            data: Vec::new(),
            iv: [0u8; 16],
        }
    }
}

/// Encrypted Payload (variable size)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncryptedPayload {
    /// Encrypted data
    pub data: Vec<u8>,
    /// Size of original payload
    pub size: usize,
}

impl EncryptedPayload {
    pub fn new(size: usize) -> Self {
        Self {
            data: Vec::new(),
            size,
        }
    }
}

/// Encrypted uint64
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncryptedUint64 {
    /// Encrypted ciphertext
    pub ciphertext: Vec<u8>,
    /// Metadata (nonce for replay protection)
    pub nonce: u64,
}

impl EncryptedUint64 {
    pub fn new() -> Self {
        Self {
            ciphertext: Vec::new(),
            nonce: 0,
        }
    }
}

/// Encrypted P2P Message
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncryptedP2PMessage {
    /// Encrypted message type
    pub message_type: EncryptedString,
    /// Encrypted message data
    pub data: EncryptedPayload,
    /// Sender nonce for replay protection
    pub sender_nonce: u64,
    /// Timestamp
    pub timestamp: u64,
}

impl EncryptedP2PMessage {
    pub fn new() -> Self {
        Self {
            message_type: EncryptedString::new(0),
            data: EncryptedPayload::new(0),
            sender_nonce: 0,
            timestamp: 0,
        }
    }
}

/// Encrypted Vote (consensus privacy)
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncryptedVote {
    /// Encrypted transaction ID (anonimato)
    pub tx_id: EncryptedString,
    /// Encrypted voter ID (anonimato)
    pub voter_id: EncryptedString,
    /// Encrypted validator ID
    pub validator_id: EncryptedString,
    /// Encrypted timestamp
    pub timestamp: EncryptedUint64,
    /// Encrypted signature
    pub signature: EncryptedSignature,
}

impl EncryptedVote {
    pub fn new() -> Self {
        Self {
            tx_id: EncryptedString::new(0),
            voter_id: EncryptedString::new(0),
            validator_id: EncryptedString::new(0),
            timestamp: EncryptedUint64::new(),
            signature: EncryptedSignature::new(),
        }
    }
}

/// Encrypted Signature
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncryptedSignature {
    /// Encrypted signature bytes
    pub signature: Vec<u8>,
    /// Metadata
    pub metadata: EncryptedSigMetadata,
}

impl EncryptedSignature {
    pub fn new() -> Self {
        Self {
            signature: Vec::new(),
            metadata: EncryptedSigMetadata::new(),
        }
    }
}

/// Encrypted Signature Metadata
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EncryptedSigMetadata {
    /// Signature algorithm
    pub algorithm: String,
    /// Key ID
    pub key_id: String,
}

impl EncryptedSigMetadata {
    pub fn new() -> Self {
        Self {
            algorithm: "Ed25519".to_string(),
            key_id: String::new(),
        }
    }
}

impl Default for EncryptedP2PMessage {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for EncryptedVote {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for EncryptedSignature {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for EncryptedSigMetadata {
    fn default() -> Self {
        Self::new()
    }
}
