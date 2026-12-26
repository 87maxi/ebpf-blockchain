//! Block types module
//!
//! Estructura formal de bloques para el blockchain eBPF
//! Contiene BlockHeader, Block, BlockSignature y BlockSummary con validación completa
//!
//! ⚠️ CONSISTENCY FIX: Block now uses flat fields as single source of truth
//! BlockHeader is derived from Block data when needed (see to_header())

use blake3::Hasher;
use serde::{Deserialize, Serialize};
use libp2p::PeerId;
use std::collections::HashSet;
use anyhow::{Result, bail};

// Re-export Transaction from config types
use crate::config::types::transaction::Transaction;

// =============================================================================
// BlockHeader - Cabecera formal del bloque (DERIVED from Block)
// =============================================================================

/// Cabecera de bloque con todos los campos requeridos para integridad verificable
/// NOTE: BlockHeader is now derived from Block, not the other way around
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlockHeader {
    /// Altura del bloque (número secuencial, comienza en 1)
    pub height: u64,
    /// Timestamp de creación en Unix epoch (segundos)
    pub timestamp: u64,
    /// ID del validador que propuso el bloque
    pub proposer_id: PeerId,
    /// Hash del bloque anterior (previo en la cadena) - [u8; 32]
    pub prev_hash: [u8; 32],
    /// Root del árbol Merkle de transacciones - [u8; 32]
    pub tx_root: [u8; 32],
    /// Root del estado después de aplicar transacciones - [u8; 32]
    pub state_root: [u8; 32],
    /// Root Merkle de todos los datos del bloque (nullifiers, signatures) - [u8; 32]
    pub merkle_root: [u8; 32],
    /// Número total de validadores en la red
    pub total_validators: usize,
}

impl BlockHeader {
    /// Construir nueva BlockHeader
    pub fn new(
        height: u64,
        timestamp: u64,
        proposer_id: PeerId,
        prev_hash: [u8; 32],
        tx_root: [u8; 32],
        state_root: [u8; 32],
        merkle_root: [u8; 32],
        total_validators: usize,
    ) -> Self {
        Self {
            height,
            timestamp,
            proposer_id,
            prev_hash,
            tx_root,
            state_root,
            merkle_root,
            total_validators,
        }
    }

    /// Calcular hash del bloque usando BLAKE3
    pub fn compute_hash(&self) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(&bincode::serialize(self).expect("Serialize BlockHeader"));
        *hasher.finalize().as_bytes()
    }

    /// Verificar que el hash calculado coincide con el esperado
    pub fn verify_hash(&self, expected_hash: &[u8; 32]) -> bool {
        let computed = self.compute_hash();
        &computed == expected_hash
    }
}

// =============================================================================
// BlockSignature - Firma de validación
// =============================================================================

/// Tipo de firma en el consenso
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum SignatureType {
    PreVote,
    PreCommit,
}

/// Firma de validación de bloque
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockSignature {
    /// Validador que firmó
    pub validator_id: PeerId,
    /// Firma Ed25519 (64 bytes)
    pub signature: [u8; 64],
    /// Tipo de firma (PreVote, PreCommit)
    pub signature_type: SignatureType,
}

// =============================================================================
// Block - Bloque completo (FLAT STRUCTURE - Single Source of Truth)
// =============================================================================

/// Bloque completo con todos los campos directamente accesibles
/// ⚠️ CONSISTENCY FIX: Flat structure is now single source of truth
/// BlockHeader is derived when needed via to_header() method
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    /// Altura del bloque
    pub height: u64,
    /// Hash del bloque (hex string)
    #[serde(default)]
    pub hash: String,
    /// Hash del bloque anterior
    #[serde(default)]
    pub parent_hash: String,
    /// Validador que propuso el bloque
    #[serde(default)]
    pub proposer: String,
    /// Timestamp de creación en Unix epoch
    #[serde(default)]
    pub timestamp: u64,
    /// Transacciones incluidas en el bloque
    pub transactions: Vec<Transaction>,
    /// Firmas de validación (PreVote + PreCommit)
    #[serde(default)]
    pub signatures: Vec<BlockSignature>,
    /// Nullifiers para防止 replay (ZK)
    #[serde(default)]
    pub nullifiers: Vec<[u8; 32]>,
    /// Número total de validadores en la red
    #[serde(default)]
    pub total_validators: usize,
    /// Votos de quorum recibidos
    #[serde(default)]
    pub quorum_votes: u64,
}

impl Block {
    /// Crear nuevo bloque con todos los campos necesarios
    pub fn new(
        height: u64,
        parent_hash: String,
        proposer: String,
        timestamp: u64,
        total_validators: usize,
        transactions: Vec<Transaction>,
    ) -> Self {
        let hash = Self::compute_initial_hash(height, &parent_hash, &proposer, timestamp);

        Self {
            height,
            hash,
            parent_hash,
            proposer,
            timestamp,
            transactions,
            signatures: vec![],
            nullifiers: vec![],
            total_validators,
            quorum_votes: 0,
        }
    }

    /// Calcular hash inicial del bloque
    fn compute_initial_hash(height: u64, parent_hash: &str, proposer: &str, timestamp: u64) -> String {
        let mut hasher = Hasher::new();
        hasher.update(height.to_string().as_bytes());
        hasher.update(parent_hash.as_bytes());
        hasher.update(proposer.as_bytes());
        hasher.update(timestamp.to_string().as_bytes());
        format!("0x{:x}", hasher.finalize().as_bytes())
    }

    /// Calcular hash completo del bloque (from flat fields)
    pub fn compute_block_hash(&self) -> String {
        Self::compute_initial_hash(self.height, &self.parent_hash, &self.proposer, self.timestamp)
    }

    /// Convert Block to BlockHeader (derive header from flat fields)
    ///
    /// ⚠️ CONSISTENCY FIX: This is the only way to get BlockHeader
    /// BlockHeader is now derived, not stored
    pub fn to_header(&self) -> BlockHeader {
        // Parse proposer as PeerId for header
        // For now, create a mock PeerId from the proposer string
        // In production, proposer should be stored as PeerId directly
        let proposer_id = PeerId::from_bytes(&[0u8; 32]).unwrap_or_else(|_| {
            // Fallback: create from bytes derived from proposer
            let mut bytes = [0u8; 32];
            let proposer_bytes = self.proposer.as_bytes();
            let len = proposer_bytes.len().min(32);
            bytes[..len].copy_from_slice(&proposer_bytes[..len]);
            PeerId::from_bytes(&bytes).unwrap_or_else(|_| {
                PeerId::from_bytes(&[0u8; 32]).unwrap()
            })
        });

        // Compute transaction root
        let tx_root = self.compute_tx_root();

        // Compute merkle root
        let merkle_root = self.compute_merkle_root();

        BlockHeader::new(
            self.height,
            self.timestamp,
            proposer_id,
            [0u8; 32], // prev_hash would need to be stored or computed
            tx_root,
            [0u8; 32], // state_root would need to be computed
            merkle_root,
            self.total_validators,
        )
    }

    /// Verificar integridad del bloque
    pub fn verify(&self) -> Result<()> {
        // 1. Verificar que no hay nullifiers duplicados
        let mut nullifier_set = HashSet::new();
        for nullifier in &self.nullifiers {
            if !nullifier_set.insert(nullifier) {
                bail!("Duplicate nullifier detected at height {}", self.height);
            }
        }

        // 2. Verificar que todas las transacciones son válidas
        for tx in &self.transactions {
            tx.verify()?;
        }

        // 3. Verificar que el número de validadores es consistente
        if self.total_validators == 0 {
            bail!("Invalid total_validators: must be > 0");
        }

        // 4. Verificar timestamp no es futuro
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if self.timestamp > now + 300 { // 5 minutos de tolerancia
            bail!("Block timestamp is in the future");
        }

        Ok(())
    }

    /// Añadir signature al bloque
    pub fn add_signature(&mut self, signature: BlockSignature) {
        self.signatures.push(signature);
    }

    /// Añadir nullifier al bloque
    pub fn add_nullifier(&mut self, nullifier: [u8; 32]) {
        self.nullifiers.push(nullifier);
    }

    /// Actualizar votos de quorum
    pub fn add_quorum_vote(&mut self) {
        self.quorum_votes += 1;
    }

    /// Verificar si tiene quorum suficiente
    pub fn has_quorum(&self) -> bool {
        self.quorum_votes > (self.total_validators as u64 * 2) / 3
    }

    /// Calcular tx_root (Merkle root simplificado de transacciones)
    pub fn compute_tx_root(&self) -> [u8; 32] {
        if self.transactions.is_empty() {
            return [0u8; 32];
        }

        let mut hasher = Hasher::new();
        for tx in &self.transactions {
            let tx_bytes = bincode::serialize(tx).expect("Serialize Transaction");
            hasher.update(&tx_bytes);
        }
        *hasher.finalize().as_bytes()
    }

    /// Calcular merkle_root de todos los datos del bloque
    pub fn compute_merkle_root(&self) -> [u8; 32] {
        let mut hasher = Hasher::new();

        // Hash de transacciones
        for tx in &self.transactions {
            let tx_bytes = bincode::serialize(tx).expect("Serialize Transaction");
            hasher.update(&tx_bytes);
        }

        // Hash de nullifiers
        for nullifier in &self.nullifiers {
            hasher.update(nullifier);
        }

        *hasher.finalize().as_bytes()
    }
}

// =============================================================================
// BlockSummary - Resumen para API
// =============================================================================

/// Resumen de bloque para respuestas de API (datos mínimos)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockSummary {
    /// Altura del bloque
    pub height: u64,
    /// Hash del bloque (hex string)
    pub hash: String,
    /// Validador que propuso
    pub proposer_id: String,
    /// Timestamp
    pub timestamp: u64,
    /// Número de transacciones
    pub transactions: usize,
    /// Número total de validadores
    pub total_validators: usize,
}

impl From<&Block> for BlockSummary {
    fn from(block: &Block) -> Self {
        Self {
            height: block.height,
            hash: block.compute_block_hash(),
            proposer_id: block.proposer.clone(),
            timestamp: block.timestamp,
            transactions: block.transactions.len(),
            total_validators: block.total_validators,
        }
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use libp2p::identity::Keypair;

    fn generate_peer_id() -> PeerId {
        let keypair = Keypair::generate_ed25519();
        PeerId::from_public_key(&keypair.public())
    }

    #[test]
    fn test_block_header_hash_deterministic() {
        let peer_id = generate_peer_id();

        let header1 = BlockHeader::new(
            1,
            1000000,
            peer_id.clone(),
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            3,
        );

        let header2 = BlockHeader::new(
            1,
            1000000,
            peer_id.clone(),
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            3,
        );

        let hash1 = header1.compute_hash();
        let hash2 = header2.compute_hash();

        assert_eq!(hash1, hash2, "Hash debe ser determinístico");
    }

    #[test]
    fn test_block_new() {
        let tx = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let mut block = Block::new(
            1,
            "parent_hash".to_string(),
            "validator_1".to_string(),
            1000000,
            3,
            vec![tx],
        );

        assert_eq!(block.height, 1);
        assert_eq!(block.proposer, "validator_1");
        assert_eq!(block.transactions.len(), 1);
        assert!(block.hash.starts_with("0x"));
    }

    #[test]
    fn test_block_verify_positive() {
        let tx = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let mut block = Block::new(
            1,
            "parent_hash".to_string(),
            "validator_1".to_string(),
            1000000,
            3,
            vec![tx],
        );

        // Verificar bloque válido
        assert!(block.verify().is_ok());
    }

    #[test]
    fn test_block_verify_duplicate_nullifier() {
        let mut block = Block::new(
            1,
            "parent_hash".to_string(),
            "validator_1".to_string(),
            1000000,
            3,
            vec![],
        );
        block.add_nullifier([1u8; 32]);
        block.add_nullifier([1u8; 32]); // Duplicate

        let result = block.verify();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Duplicate nullifier"));
    }

    #[test]
    fn test_compute_tx_root_empty() {
        let block = Block::new(
            1,
            "parent_hash".to_string(),
            "validator_1".to_string(),
            1000000,
            3,
            vec![],
        );
        let tx_root = block.compute_tx_root();

        // Empty transactions should return zero hash
        assert_eq!(tx_root, [0u8; 32]);
    }

    #[test]
    fn test_block_summary_from_block() {
        let tx1 = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let tx2 = Transaction::new("tx_002".to_string(), "data_002".to_string(), 2);
        let block = Block::new(
            42,
            "parent_hash".to_string(),
            "validator_1".to_string(),
            2000000,
            5,
            vec![tx1, tx2],
        );

        let summary = BlockSummary::from(&block);

        assert_eq!(summary.height, 42);
        assert_eq!(summary.transactions, 2);
        assert_eq!(summary.total_validators, 5);
        assert!(summary.hash.starts_with("0x"));
    }

    #[test]
    fn test_block_to_header() {
        let tx = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let block = Block::new(
            1,
            "parent_hash".to_string(),
            "validator_1".to_string(),
            1000000,
            3,
            vec![tx],
        );

        // Convert to header
        let header = block.to_header();

        // Verify header derived correctly
        assert_eq!(header.height, block.height);
        assert_eq!(header.timestamp, block.timestamp);
        assert_eq!(header.total_validators, block.total_validators);
    }

    #[test]
    fn test_block_consistency_flat_vs_header() {
        let tx = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let block = Block::new(
            42,
            "parent_hash".to_string(),
            "validator_1".to_string(),
            2000000,
            5,
            vec![tx],
        );

        // Flat field access
        let flat_height = block.height;
        let flat_timestamp = block.timestamp;
        let flat_proposer = block.proposer.clone();
        let flat_validators = block.total_validators;

        // Header derivation
        let header = block.to_header();

        // Header should match flat fields
        assert_eq!(header.height, flat_height);
        assert_eq!(header.timestamp, flat_timestamp);
        assert_eq!(header.total_validators, flat_validators);
        // proposer_id is derived from proposer string
        assert_eq!(header.proposer_id.to_string(), flat_proposer);

        // BlockSummary from Block
        let summary = BlockSummary::from(&block);
        assert_eq!(summary.height, flat_height);
        assert_eq!(summary.timestamp, flat_timestamp);
    }
}
