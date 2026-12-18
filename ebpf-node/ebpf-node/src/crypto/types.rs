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

// =============================================================================
// Tests Unitarios
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encrypted_string_new() {
        let es = EncryptedString::new(42);
        assert_eq!(es.length, 42);
        assert!(es.data.is_empty());
        assert_eq!(es.iv, [0u8; 16]);
    }

    #[test]
    fn test_encrypted_payload_new() {
        let ep = EncryptedPayload::new(128);
        assert_eq!(ep.size, 128);
        assert!(ep.data.is_empty());
    }

    #[test]
    fn test_encrypted_uint64_new() {
        let eu = EncryptedUint64::new();
        assert!(eu.ciphertext.is_empty());
        assert_eq!(eu.nonce, 0);
    }

    #[test]
    fn test_encrypted_p2p_message_new() {
        let ep = EncryptedP2PMessage::new();
        assert_eq!(ep.message_type.length, 0);
        assert_eq!(ep.data.size, 0);
        assert_eq!(ep.sender_nonce, 0);
        assert_eq!(ep.timestamp, 0);
    }

    #[test]
    fn test_encrypted_vote_new() {
        let ev = EncryptedVote::new();
        assert_eq!(ev.tx_id.length, 0);
        assert_eq!(ev.voter_id.length, 0);
        assert_eq!(ev.validator_id.length, 0);
        assert_eq!(ev.timestamp.nonce, 0);
        assert!(ev.signature.signature.is_empty());
    }

    #[test]
    fn test_encrypted_signature_new() {
        let es = EncryptedSignature::new();
        assert!(es.signature.is_empty());
        assert_eq!(es.metadata.algorithm, "Ed25519");
        assert!(es.metadata.key_id.is_empty());
    }

    #[test]
    fn test_encrypted_sig_metadata_new() {
        let esm = EncryptedSigMetadata::new();
        assert_eq!(esm.algorithm, "Ed25519");
        assert!(esm.key_id.is_empty());
    }

    #[test]
    fn test_encrypted_string_clone() {
        let es1 = EncryptedString::new(100);
        let es2 = es1.clone();
        assert_eq!(es1.length, es2.length);
        assert_eq!(es1.data, es2.data);
        assert_eq!(es1.iv, es2.iv);
    }

    #[test]
    fn test_encrypted_vote_clone() {
        let ev1 = EncryptedVote::new();
        ev1.tx_id.length = 50;
        let ev2 = ev1.clone();
        assert_eq!(ev1.tx_id.length, ev2.tx_id.length);
    }

    #[test]
    fn test_encrypted_types_serialization() {
        let es = EncryptedString::new(42);
        let serialized = serde_json::to_string(&es).unwrap();
        let deserialized: EncryptedString = serde_json::from_str(&serialized).unwrap();
        assert_eq!(es.length, deserialized.length);
    }

    #[test]
    fn test_encrypted_payload_serialization() {
        let mut ep = EncryptedPayload::new(128);
        ep.data = vec![1u8, 2, 3, 4, 5];
        let serialized = serde_json::to_string(&ep).unwrap();
        let deserialized: EncryptedPayload = serde_json::from_str(&serialized).unwrap();
        assert_eq!(ep.size, deserialized.size);
        assert_eq!(ep.data, deserialized.data);
    }

    #[test]
    fn test_encrypted_vote_serialization() {
        let ev = EncryptedVote::new();
        ev.tx_id.length = 10;
        ev.voter_id.length = 20;
        let serialized = serde_json::to_string(&ev).unwrap();
        let deserialized: EncryptedVote = serde_json::from_str(&serialized).unwrap();
        assert_eq!(ev.tx_id.length, deserialized.tx_id.length);
        assert_eq!(ev.voter_id.length, deserialized.voter_id.length);
    }

    #[test]
    fn test_encrypted_p2p_message_serialization() {
        let ep = EncryptedP2PMessage::new();
        ep.sender_nonce = 42;
        ep.timestamp = 1234567890;
        let serialized = serde_json::to_string(&ep).unwrap();
        let deserialized: EncryptedP2PMessage = serde_json::from_str(&serialized).unwrap();
        assert_eq!(ep.sender_nonce, deserialized.sender_nonce);
        assert_eq!(ep.timestamp, deserialized.timestamp);
    }

    #[test]
    fn test_encrypted_types_default() {
        let es: EncryptedString = Default::default();
        assert_eq!(es.length, 0);

        let ep: EncryptedPayload = Default::default();
        assert_eq!(ep.size, 0);

        let eu: EncryptedUint64 = Default::default();
        assert_eq!(eu.nonce, 0);

        let epm: EncryptedP2PMessage = Default::default();
        assert_eq!(epm.sender_nonce, 0);

        let ev: EncryptedVote = Default::default();
        assert_eq!(ev.tx_id.length, 0);

        let esig: EncryptedSignature = Default::default();
        assert!(esig.signature.is_empty());
    }

    #[test]
    fn test_encrypted_string_data_operations() {
        let mut es = EncryptedString::new(50);
        es.data = vec![0u8; 50];
        assert_eq!(es.data.len(), 50);

        es.data.clear();
        assert!(es.data.is_empty());
    }

    #[test]
    fn test_encrypted_payload_data_operations() {
        let mut ep = EncryptedPayload::new(64);
        ep.data = vec![1u8, 2, 3, 4, 5];
        ep.size = 5;

        assert_eq!(ep.data.len(), 5);
        assert_eq!(ep.size, 5);
    }
}
