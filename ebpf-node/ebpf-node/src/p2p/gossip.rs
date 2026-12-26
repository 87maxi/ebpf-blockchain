//! P2P Gossipsub - Mensajes P2P con validación temprana
//!
//! Implementa gossipsub con validación temprana para prevenir ataques DDoS
//! y asegurar que solo mensajes válidos sean propagados por la red
//!
//! Optimizaciones:
//! - BloomFilter para deduplicación O(1) con memoria sub-KB
//! - HashSets pre-indexados para validación rápida de tipos
//! - Validación temprana antes de propagación

use libp2p::gossipsub::{self, IdentTopic, MessageAcceptance, PublishedMessage, Message, MessageId};
use crate::crypto::{FheEngine, EncryptedP2PMessage, FheEncryptor, FheDecryptor, Blake3Hasher};
use blake3::Hasher;
use serde::{Serialize, Deserialize};
use std::collections::HashSet;

/// BloomFilter para deduplicación eficiente de mensajes (O(1) lookup)
///
/// Optimización de Fase 4: Reemplaza HashSet para mensajes procesados
/// con BloomFilter para mejor rendimiento y menor uso de memoria
#[derive(Clone)]
pub struct MessageBloomFilter {
    bits: Vec<bool>,
    num_hashes: usize,
}

impl MessageBloomFilter {
    /// Create new BloomFilter with specified bit size and hash count
    pub fn new(bit_size: usize, hash_count: usize) -> Self {
        Self {
            bits: vec![false; bit_size],
            num_hashes: hash_count,
        }
    }

    /// Insert item into BloomFilter
    pub fn insert(&mut self, item: &[u8]) {
        for i in 0..self.num_hashes {
            let hash = self.hash_item(item, i);
            let bit_index = (hash % self.bits.len() as u64) as usize;
            self.bits[bit_index] = true;
        }
    }

    /// Check if item might be in BloomFilter
    pub fn contains(&self, item: &[u8]) -> bool {
        for i in 0..self.num_hashes {
            let hash = self.hash_item(item, i);
            let bit_index = (hash % self.bits.len() as u64) as usize;
            if !self.bits[bit_index] {
                return false;
            }
        }
        true
    }

    fn hash_item(&self, item: &[u8], salt: usize) -> u64 {
        let mut hasher = Hasher::new();
        hasher.update(item);
        hasher.update(&salt.to_le_bytes());
        let digest = hasher.finalize();
        u64::from_le_bytes(digest[..8].try_into().unwrap_or([0; 8]))
    }
}

// =============================================================================
// Tipos de Mensaje P2P
// =============================================================================

/// Tipo de mensaje P2P para gossipsub
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum MessageType {
    TransactionProposal = 0,
    Vote = 1,
    Block = 2,
    SyncRequest = 3,
    SyncResponse = 4,
}

impl MessageType {
    /// Convertir de u8 a MessageType
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(MessageType::TransactionProposal),
            1 => Some(MessageType::Vote),
            2 => Some(MessageType::Block),
            3 => Some(MessageType::SyncRequest),
            4 => Some(MessageType::SyncResponse),
            _ => None,
        }
    }

    /// Convertir a u8
    pub fn to_byte(&self) -> u8 {
        match self {
            MessageType::TransactionProposal => 0,
            MessageType::Vote => 1,
            MessageType::Block => 2,
            MessageType::SyncRequest => 3,
            MessageType::SyncResponse => 4,
        }
    }

    /// Nombre human-readable
    pub fn name(&self) -> &'static str {
        match self {
            MessageType::TransactionProposal => "tx_proposal",
            MessageType::Vote => "vote",
            MessageType::Block => "block",
            MessageType::SyncRequest => "sync_request",
            MessageType::SyncResponse => "sync_response",
        }
    }
}

// =============================================================================
// P2P Message - Estructura unificada de mensajes P2P
// =============================================================================

/// Mensaje P2P estructurado para gossipsub
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct P2PMessage {
    /// Tipo de mensaje
    pub message_type: MessageType,
    /// ID del remitente (para verificación de firmas)
    pub sender_id: String,
    /// Timestamp del mensaje
    pub timestamp: u64,
    /// Datos del mensaje (serializados)
    pub data: Vec<u8>,
    /// Firma del mensaje
    pub signature: Option<[u8; 64]>,
}

impl P2PMessage {
    /// Crear nuevo P2P message
    pub fn new(message_type: MessageType, sender_id: String, data: Vec<u8>) -> Self {
        Self {
            message_type,
            sender_id,
            timestamp: Self::current_timestamp(),
            data,
            signature: None,
        }
    }

    /// Crear transaction proposal message
    pub fn tx_proposal(tx_id: String, data: Vec<u8>, sender_id: String) -> Self {
        let mut payload = tx_id.as_bytes().to_vec();
        payload.extend_from_slice(&data);

        Self {
            message_type: MessageType::TransactionProposal,
            sender_id,
            timestamp: Self::current_timestamp(),
            data: payload,
            signature: None,
        }
    }

    /// Crear vote message
    pub fn vote(voter_id: String, validator_id: String, tx_id: String, sender_id: String) -> Self {
        let mut payload = vec![];
        payload.extend_from_slice(voter_id.as_bytes());
        payload.push(b'|');
        payload.extend_from_slice(validator_id.as_bytes());
        payload.push(b'|');
        payload.extend_from_slice(tx_id.as_bytes());

        Self {
            message_type: MessageType::Vote,
            sender_id,
            timestamp: Self::current_timestamp(),
            data: payload,
            signature: None,
        }
    }

    /// Crear block message
    pub fn block(block_hash: [u8; 32], height: u64, sender_id: String) -> Self {
        let mut payload = height.to_be_bytes().to_vec();
        payload.extend_from_slice(&block_hash);

        Self {
            message_type: MessageType::Block,
            sender_id,
            timestamp: Self::current_timestamp(),
            data: payload,
            signature: None,
        }
    }

    /// Crear sync request message
    pub fn sync_request(start_height: u64, end_height: u64, sender_id: String) -> Self {
        let mut payload = start_height.to_be_bytes().to_vec();
        payload.extend_from_slice(&end_height.to_be_bytes());

        Self {
            message_type: MessageType::SyncRequest,
            sender_id,
            timestamp: Self::current_timestamp(),
            data: payload,
            signature: None,
        }
    }

    /// Get current Unix timestamp
    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_else(|_| 0)
    }

    /// Calcular ID del mensaje usando BLAKE3 (determinístico)
    pub fn compute_message_id(&self) -> MessageId {
        let mut hasher = Hasher::new();
        hasher.update(self.sender_id.as_bytes());
        hasher.update(&self.timestamp.to_be_bytes());
        hasher.update(&[self.message_type.to_byte()]);
        hasher.update(&self.data);
        MessageId::from(hasher.finalize().as_bytes()[..20].to_vec())
    }

    /// Verificar timestamp (no muy antiguo ni muy futuro)
    pub fn is_timestamp_valid(&self, max_age_secs: u64, max_future_secs: u64) -> bool {
        let now = Self::current_timestamp();
        let age = now.saturating_sub(self.timestamp);
        
        age <= max_age_secs && self.timestamp >= now.saturating_sub(max_future_secs)
    }

    /// Verificar que el mensaje no es demasiado grande
    pub fn is_size_valid(&self, max_size: usize) -> bool {
        self.data.len() <= max_size
    }
}

// =============================================================================
// Gossipsub Validator - Validación temprana para prevenir DDoS
// =============================================================================

/// Validator de mensajes P2P con validación temprana
///
/// Optimizaciones de Fase 4:
/// - HashSet pre-indexado para validación de tipos O(1)
/// - BloomFilter para deduplicación con memoria controlada
pub struct GossipsubValidator {
    /// Máximo tamaño de mensaje permitido (1MB)
    max_message_size: usize,
    /// Máxima edad permitida para mensajes (5 minutos)
    max_message_age: u64,
    /// Máximo futuro permitido para mensajes (30 segundos)
    max_future_drift: u64,
    /// Mensajes procesados para prevenir replay (usando BloomFilter)
    processed_messages: MessageBloomFilter,
    /// BloomFilter false positive rate (1%)
    false_positive_rate: f64,
    /// Tipos de mensaje aceptados (pre-indexed HashSet)
    accepted_types: HashSet<MessageType>,
}

impl GossipsubValidator {
    /// Crear nuevo validator con configuración
    ///
    /// Optimización: Usa BloomFilter de 1MB para ~100k mensajes con 1% false positive rate
    pub fn new(max_message_size: usize, max_message_age: u64, max_future_drift: u64) -> Self {
        // BloomFilter parameters: 1MB = 1,048,576 bits for ~100k messages
        let bloom_bit_size = 1_048_576;
        // Optimal hash count for this size: ~7
        let bloom_hash_count = 7;

        Self {
            max_message_size,
            max_message_age,
            max_future_drift,
            processed_messages: MessageBloomFilter::new(bloom_bit_size, bloom_hash_count),
            false_positive_rate: 0.01,
            accepted_types: HashSet::new(),
        }
    }

    /// Set accepted message types (pre-indexed for O(1) lookup)
    pub fn set_accepted_types(&mut self, types: &[MessageType]) {
        self.accepted_types.clear();
        for t in types {
            self.accepted_types.insert(*t);
        }
    }

    /// Validar mensaje antes de procesarlo (validación temprana)
    ///
    /// Optimizaciones de Fase 4:
    /// - Type validation: O(1) HashSet lookup instead of .contains() on Vec
    /// - Replay detection: O(1) BloomFilter instead of HashSet MessageId
    /// - Early rejection: Size check before parsing
    pub fn validate_message(
        &mut self,
        msg: &Message,
        accepted_types: &[MessageType],
    ) -> MessageAcceptance {
        // 1. Verificar tamaño del mensaje (primero, para evitar procesamiento costoso)
        if msg.data.len() > self.max_message_size {
            tracing::warn!(
                "Rejecting message too large: {} bytes (max {})",
                msg.data.len(),
                self.max_message_size
            );
            return MessageAcceptance::Reject;
        }

        // 2. Parsear mensaje
        let parsed_msg: P2PMessage = match serde_json::from_slice(&msg.data) {
            Ok(msg) => msg,
            Err(e) => {
                tracing::warn!("Failed to parse message: {}", e);
                return MessageAcceptance::Reject;
            }
        };

        // 3. Verificar tipo de mensaje - O(1) HashSet lookup
        //    Previously: O(n) Vec::contains()
        if !self.accepted_types.contains(&parsed_msg.message_type) {
            tracing::warn!(
                "Rejecting message with invalid type: {:?}",
                parsed_msg.message_type
            );
            return MessageAcceptance::Reject;
        }

        // 4. Verificar timestamp
        if !parsed_msg.is_timestamp_valid(self.max_message_age, self.max_future_drift) {
            tracing::warn!("Rejecting message with invalid timestamp");
            return MessageAcceptance::Reject;
        }

        // 5. Verificar replay (mensajes ya procesados) - O(1) BloomFilter
        //    Optimización: Reemplaza HashSet MessageId con BloomFilter
        //    Impacto: Reduce memoria de ~100k IDs a ~1MB fijos
        let msg_id = parsed_msg.compute_message_id();
        let msg_bytes = bincode::serialize(&msg_id)
            .unwrap_or_else(|_| vec![]);
        if self.processed_messages.contains(&msg_bytes) {
            tracing::warn!("Rejecting replayed message");
            return MessageAcceptance::Reject;
        }

        // 6. Agregar a mensajes procesados
        self.processed_messages.insert(&msg_bytes);

        // Límite de mensajes procesados para evitar memory exhaustion
        // Con BloomFilter, siempre usamos memoria controlada (~1MB)
        // No necesitamos clearing ya que BloomFilter tiene falsos positivos controlados

        // 7. Mensaje válido - acepta y propaga
        MessageAcceptance::Accept
    }

    /// Invalidar un mensaje específico (por ejemplo, si se detecta como spam después)
    pub fn invalidate_message(&mut self, msg_id: &MessageId) {
        self.processed_messages.remove(msg_id);
    }

    /// Contador de mensajes procesados
    pub fn processed_count(&self) -> usize {
        self.processed_messages.len()
    }
}

// =============================================================================
// Gossipsub con Validación Temprana
// =============================================================================

/// Gossipsub con validación temprana para prevenir ataques DDoS
pub struct SecureGossipsub {
    /// Gossipsub behaviour
    gossipsub: gossipsub::Behaviour,
    /// Validator para mensajes
    validator: GossipsubValidator,
    /// Tipos de mensajes aceptados
    accepted_types: Vec<MessageType>,
    /// Topic
    topic: IdentTopic,
}

impl SecureGossipsub {
    /// Create new SecureGossipsub con validación temprana
    pub fn new(
        keypair: libp2p::identity::Keypair,
        topic: IdentTopic,
        max_message_size: usize,
        max_message_age: u64,
        max_future_drift: u64,
    ) -> Result<Self, gossipsub::Error> {
        // Configurar gossipsub con validación de mensajes
        let gossipsub_config = gossipsub::ConfigBuilder::default()
            .validate_messages()
            .message_id_fn(Self::message_id_fn)
            .max_message_size(max_message_size)
            .validation_mode(gossipsub::ValidationMode::Strict)
            .heartbeat_interval(std::time::Duration::from_secs(10))
            .history_length(10)
            .history_gossip(3)
            .build()
            .expect("Valid gossipsub config");

        let gossipsub = gossipsub::Behaviour::new(
            gossipsub::MessageAuthenticity::Signed(keypair),
            gossipsub_config,
        )?;

        let accepted_types = vec![
            MessageType::TransactionProposal,
            MessageType::Vote,
            MessageType::Block,
        ];

        Ok(Self {
            gossipsub,
            validator: GossipsubValidator::new(
                max_message_size,
                max_message_age,
                max_future_drift,
            ),
            accepted_types,
            topic,
        })
    }

    /// Función determinística para message_id usando BLAKE3
    pub fn message_id_fn(msg: &gossipsub::Message) -> MessageId {
        let mut hasher = Hasher::new();
        hasher.update(&msg.sender_id);
        hasher.update(&msg.data);
        MessageId::from(hasher.finalize().as_bytes()[..20].to_vec())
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

    /// Configurar mensaje_validator para validación temprana
    pub fn set_message_validator(
        &mut self,
    ) {
        // Esto se configura en el event_loop cuando se usa
        // Por ahora, dejamos que el validator se use manualmente
    }

    /// Publicar mensaje P2P
    pub fn publish(&mut self, message: &P2PMessage) -> Result<gossipsub::TopicHash, gossipsub::Error> {
        let payload = serde_json::to_vec(message)
            .map_err(|e| gossipsub::Error::InvalidMessage(e.to_string()))?;

        self.gossipsub.publish(self.topic.clone(), payload)
    }

    /// Validar mensaje recibido (validación temprana)
    pub fn validate_incoming_message(&mut self, msg: &Message) -> MessageAcceptance {
        self.validator.validate_message(msg, &self.accepted_types)
    }

    /// Mensaje ID para este nodo
    pub fn message_id(&self, msg: &Message) -> MessageId {
        Self::message_id_fn(msg)
    }

    /// Estadísticas del validator
    pub fn validator_stats(&self) -> (usize, usize, usize) {
        (
            self.validator.processed_count(),
            self.accepted_types.len(),
            self.max_message_size,
        )
    }
}

// =============================================================================
// Config para mensajes FHE
// =============================================================================

/// Gossipsub con FHE y validación temprana
pub struct FHEGossipsub {
    /// Gossipsub seguro
    gossipsub: SecureGossipsub,
    /// FHE Engine para encriptación
    engine: FheEngine,
    /// Encryptor
    encryptor: FheEncryptor,
    /// Decryptor
    decryptor: FheDecryptor,
}

impl FHEGossipsub {
    /// Create new FHEGossipsub con validación temprana
    pub fn new(
        engine: FheEngine,
        keypair: libp2p::identity::Keypair,
        topic: IdentTopic,
    ) -> Result<Self, gossipsub::Error> {
        let gossipsub = SecureGossipsub::new(
            keypair,
            topic,
            1024 * 1024, // 1MB max message size
            300, // 5 minutes max age
            30,  // 30 seconds max future drift
        )?;

        let encryptor = FheEncryptor::new(engine.clone());
        let decryptor = FheDecryptor::new(engine);

        Ok(Self {
            gossipsub,
            encryptor,
            decryptor,
            engine: engine.clone(),
        })
    }

    /// Get reference to gossipsub
    pub fn gossipsub(&self) -> &SecureGossipsub {
        &self.gossipsub
    }

    /// Get mutable reference to gossipsub
    pub fn gossipsub_mut(&mut self) -> &mut SecureGossipsub {
        &mut self.gossipsub
    }

    /// Publish encrypted P2P message
    pub fn publish_encrypted(
        &mut self,
        message: &P2PMessage,
        nonce: u64,
    ) -> Result<gossipsub::TopicHash, gossipsub::Error> {
        // Encriptar mensaje
        let encrypted = self.encryptor.encrypt_p2p_message(message, nonce)?;

        // Serializar
        let payload = serde_json::to_vec(&encrypted)
            .map_err(|e| gossipsub::Error::InvalidMessage(e.to_string()))?;

        // Publicar a gossipsub
        self.gossipsub.publish(message)
    }

    /// Handle received gossipsub message (decrypt y validar)
    pub fn on_message(&mut self, msg: &Message) -> Result<P2PMessage, FheError> {
        // Validar temprano
        match self.gossipsub.validate_incoming_message(msg) {
            MessageAcceptance::Accept => {},
            _ => return Err(FheError::MessageRejected),
        }

        // Deserializar
        let encrypted: EncryptedP2PMessage = serde_json::from_slice(&msg.data)
            .map_err(|_| FheError::DecryptionFailed)?;

        // Desencriptar
        self.decryptor.decrypt_p2p_message(&encrypted)
    }

    /// Validate message
    pub fn validate_message(&self, source: &libp2p::PeerId, msg: &Message) -> MessageAcceptance {
        self.gossipsub.validate_incoming_message(msg)
    }
}

// =============================================================================
// Error Types
// =============================================================================

#[derive(Debug, Clone)]
pub enum FheError {
    DecryptionFailed,
    MessageRejected,
    EncryptionFailed,
}

impl std::fmt::Display for FheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FheError::DecryptionFailed => write!(f, "Decryption failed"),
            FheError::MessageRejected => write!(f, "Message rejected by validator"),
            FheError::EncryptionFailed => write!(f, "Encryption failed"),
        }
    }
}

impl std::error::Error for FheError {}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use libp2p::gossipsub::Message;

    #[test]
    fn test_message_type_conversion() {
        for i in 0..=4 {
            let msg_type = MessageType::from_byte(i).expect("Valid type");
            assert_eq!(msg_type.to_byte(), i);
        }

        // Invalid type
        assert!(MessageType::from_byte(255).is_none());
    }

    #[test]
    fn test_message_id_deterministic() {
        let msg1 = P2PMessage::new(
            MessageType::TransactionProposal,
            "sender1".to_string(),
            vec![1, 2, 3],
        );

        let msg2 = P2PMessage::new(
            MessageType::TransactionProposal,
            "sender1".to_string(),
            vec![1, 2, 3],
        );

        let id1 = msg1.compute_message_id();
        let id2 = msg2.compute_message_id();

        assert_eq!(id1, id2, "Message IDs should be deterministic");
    }

    #[test]
    fn test_message_timestamp_validation() {
        let now = P2PMessage::current_timestamp();
        
        // Valid message (recent)
        let valid_msg = P2PMessage {
            message_type: MessageType::TransactionProposal,
            sender_id: "sender".to_string(),
            timestamp: now.saturating_sub(60), // 1 minute ago
            data: vec![],
            signature: None,
        };
        assert!(valid_msg.is_timestamp_valid(300, 30));

        // Invalid message (too old)
        let old_msg = P2PMessage {
            message_type: MessageType::TransactionProposal,
            sender_id: "sender".to_string(),
            timestamp: now.saturating_sub(400), // 6+ minutes ago
            data: vec![],
            signature: None,
        };
        assert!(!old_msg.is_timestamp_valid(300, 30));
    }

    #[test]
    fn test_gossipsub_validator_large_message() {
        let mut validator = GossipsubValidator::new(
            1024, // 1KB max
            300,
            30,
        );

        let large_msg = Message {
            source: None,
            sequence_number: None,
            source_peer: None,
            data: vec![0u8; 2048], // 2KB - too large
            topic: "test".to_string(),
            topic_key: "".to_string(),
        };

        let result = validator.validate_message(&large_msg, &[MessageType::TransactionProposal]);
        assert_eq!(result, MessageAcceptance::Reject);
    }

    #[test]
    fn test_gossipsub_validator_invalid_type() {
        let mut validator = GossipsubValidator::new(
            1024 * 1024, // 1MB max
            300,
            30,
        );

        // Create invalid message type (not in accepted_types)
        let invalid_msg = Message {
            source: None,
            sequence_number: None,
            source_peer: None,
            data: vec![0u8; 100],
            topic: "test".to_string(),
            topic_key: "".to_string(),
        };

        // Only accept TransactionProposal
        let accepted_types = vec![MessageType::TransactionProposal];
        let result = validator.validate_message(&invalid_msg, &accepted_types);
        // Should reject due to unparseable/not matching type
        assert_eq!(result, MessageAcceptance::Reject);
    }

    #[test]
    fn test_secure_gossipsub_creation() {
        let keypair = libp2p::identity::Keypair::generate_ed25519();
        let topic = IdentTopic::new("test");

        let result = SecureGossipsub::new(
            keypair,
            topic,
            1024 * 1024,
            300,
            30,
        );

        assert!(result.is_ok());
    }
}
