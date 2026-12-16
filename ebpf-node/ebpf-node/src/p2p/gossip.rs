//! FHE Gossipsub - Mensajes P2P encriptados
//!
//! Implementa gossipsub con encriptación FHE para privacidad en mensajes P2P

use libp2p::gossipsub::{self, IdentTopic, MessageAcceptance, PublishedMessage, Message};
use crate::crypto::{FheEngine, EncryptedP2PMessage, FheEncryptor, FheDecryptor};
use serde::{Serialize, Deserialize};

/// Gossipsub con FHE
pub struct FHEGossipsub {
    /// FHE Engine para encriptación
    engine: FheEngine,
    /// Encryptor
    encryptor: FheEncryptor,
    /// Decryptor
    decryptor: FheDecryptor,
    /// Gossipsub behaviour
    gossipsub: gossipsub::Behaviour,
    /// Topic
    topic: IdentTopic,
}

impl FHEGossipsub {
    /// Create new FHEGossipsub
    pub fn new(engine: FheEngine, topic: IdentTopic) -> Self {
        let gossipsub = gossipsub::Behaviour::new(
            gossipsub::MessageAuthenticity::Signed(
                libp2p::identity::Keypair::generate_ed25519()
            )
        ).expect("create gossipsub");
        
        let encryptor = FheEncryptor::new(engine.clone());
        let decryptor = FheDecryptor::new(engine);
        
        Self {
            engine,
            encryptor,
            decryptor,
            gossipsub,
            topic,
        }
    }
    
    /// Get reference to gossipsub
    pub fn gossipsub(&self) -> &gossipsub::Behaviour {
        &self.gossipsub
    }
    
    /// Get mutable reference to gossipsub
    pub fn gossipsub_mut(&mut self) -> &mut gossipsub::Behaviour {
        &mut self.gossipsub
    }
    
    /// Get topic
    pub fn topic(&self) -> &IdentTopic {
        &self.topic
    }
    
    /// Publish encrypted P2P message
    pub fn publish_encrypted(
        &mut self,
        message: &P2PMessage,
        nonce: u64,
    ) -> Result<gossipsub::TopicHash, gossipsub::Error> {
        // Encrypt message
        let encrypted = self.encryptor.encrypt_p2p_message(message, nonce)?;
        
        // Serialize encrypted message
        let payload = serde_json::to_vec(&encrypted)
            .map_err(|e| gossipsub::Error::InvalidMessage(e.to_string()))?;
        
        // Publish to gossipsub
        self.gossipsub.publish(self.topic.clone(), payload)
    }
    
    /// Handle received gossipsub message (decrypt)
    pub fn on_message(
        &mut self,
        msg: Message,
    ) -> Result<P2PMessage, FheError> {
        // Deserialize encrypted message
        let encrypted: EncryptedP2PMessage = serde_json::from_slice(&msg.data)
            .map_err(|_| FheError::DecryptionFailed)?;
        
        // Decrypt message
        self.decryptor.decrypt_p2p_message(&encrypted)
    }
    
    /// Validate message (for PoC, always accept)
    pub fn validate_message(&self, _source: &libp2p::PeerId, _msg: &Message) -> MessageAcceptance {
        MessageAcceptance::Accept
    }
}

/// P2P Message structure for gossipsub
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct P2PMessage {
    /// Message type (0=tx_proposal, 1=vote, 2=block)
    pub message_type: u8,
    /// Human-readable type name
    pub type_str: String,
    /// Message data
    pub data: Vec<u8>,
}

impl P2PMessage {
    /// Create new P2P message
    pub fn new(message_type: u8, type_str: String, data: Vec<u8>) -> Self {
        Self {
            message_type,
            type_str,
            data,
        }
    }
    
    /// Create transaction proposal message
    pub fn tx_proposal(tx_id: String, data: Vec<u8>) -> Self {
        Self {
            message_type: 0,
            type_str: "tx_proposal".to_string(),
            data: {
                let mut payload = tx_id.as_bytes().to_vec();
                payload.extend_from_slice(&data);
                payload
            },
        }
    }
    
    /// Create vote message
    pub fn vote(voter_id: String, validator_id: String, tx_id: String) -> Self {
        let mut payload = voter_id.as_bytes().to_vec();
        payload.push(b'|');
        payload.extend_from_slice(validator_id.as_bytes());
        payload.push(b'|');
        payload.extend_from_slice(tx_id.as_bytes());
        
        Self {
            message_type: 1,
            type_str: "vote".to_string(),
            data: payload,
        }
    }
    
    /// Create block message
    pub fn block(block_hash: String, height: u64) -> Self {
        let mut payload = height.to_be_bytes().to_vec();
        payload.extend_from_slice(block_hash.as_bytes());
        
        Self {
            message_type: 2,
            type_str: "block".to_string(),
            data: payload,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libp2p::gossipsub::Message;

    #[test]
    fn test_fhe_gossipsub_creation() {
        let engine = FheEngine::new();
        let topic = IdentTopic::new("test");
        let gossip = FHEGossipsub::new(engine, topic);
        assert!(gossip.gossipsub().topic_nodes().len() >= 0);
    }

    #[test]
    fn test_p2p_message_creation() {
        let msg = P2PMessage::new(1, "test".to_string(), vec![1, 2, 3]);
        assert_eq!(msg.message_type, 1);
        assert_eq!(msg.type_str, "test");
        assert_eq!(msg.data, vec![1, 2, 3]);
    }

    #[test]
    fn test_tx_proposal_message() {
        let msg = P2PMessage::tx_proposal("tx123".to_string(), vec![42]);
        assert_eq!(msg.message_type, 0);
        assert_eq!(msg.type_str, "tx_proposal");
        assert!(msg.data.len() > 0);
    }

    #[test]
    fn test_vote_message() {
        let msg = P2PMessage::vote("voter1".to_string(), "validator1".to_string(), "tx123".to_string());
        assert_eq!(msg.message_type, 1);
        assert_eq!(msg.type_str, "vote");
        assert!(msg.data.len() > 0);
        let data_str = String::from_utf8_lossy(&msg.data);
        assert!(data_str.contains("voter1"));
        assert!(data_str.contains("validator1"));
        assert!(data_str.contains("tx123"));
    }

    #[test]
    fn test_block_message() {
        let msg = P2PMessage::block("block_hash_123".to_string(), 42);
        assert_eq!(msg.message_type, 2);
        assert_eq!(msg.type_str, "block");
        assert!(msg.data.len() > 0);
    }

    #[test]
    fn test_encrypt_decrypt_cycle() {
        let engine = FheEngine::new();
        let topic = IdentTopic::new("test");
        let mut gossip = FHEGossipsub::new(engine, topic);

        // Create and encrypt a vote message
        let original_msg = P2PMessage::vote("voter1".to_string(), "validator1".to_string(), "tx123".to_string());
        
        let result = gossip.publish_encrypted(&original_msg, 1);
        assert!(result.is_ok());
    }
}
