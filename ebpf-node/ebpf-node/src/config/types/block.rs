//! Block types module

//! Estructura formal de bloques para el blockchain eBPF
//!
//! ⚠️ CONSISTENCY FIX: Block uses flat fields as single source of truth

use blake3::Hasher;
use serde::{Deserialize, Serialize};
use libp2p::PeerId;
use std::collections::HashSet;
use anyhow::{Result, bail};

// Re-export Transaction and BlockHash from config types
use crate::config::types::{BlockHash, Transaction};

// =============================================================================
// BlockHeader - Cabecera formal del bloque (DERIVED from Block)
// =============================================================================

/// Cabecera de bloque con todos los campos requeridos para integridad verificable
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlockHeader {
    pub height: u64,
    pub timestamp: u64,
    pub proposer_id: PeerId,
    pub prev_hash: [u8; 32],
    pub tx_root: [u8; 32],
    pub state_root: [u8; 32],
    pub merkle_root: [u8; 32],
    pub total_validators: usize,
}

impl BlockHeader {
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
    pub validator_id: PeerId,
    pub signature: [u8; 64],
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
    /// Hash del bloque (BlockHash)
    #[serde(default)]
    pub hash: BlockHash,
    /// Hash del bloque anterior
    #[serde(default)]
    pub parent_hash: BlockHash,
    /// Validador que propuso el bloque
    #[serde(default)]
    pub proposer: ValidatorId,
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
    /// Create new block with all fields needed
    pub fn new(
        height: u64,
        parent_hash: BlockHash,
        proposer: ValidatorId,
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

    /// Calculate initial block hash
    fn compute_initial_hash(height: u64, parent_hash: &BlockHash, proposer: &ValidatorId, timestamp: u64) -> BlockHash {
        let mut hasher = Hasher::new();
        hasher.update(height.to_string().as_bytes());
        hasher.update(parent_hash.as_bytes());
        hasher.update(proposer.to_base58().as_bytes());
        hasher.update(timestamp.to_string().as_bytes());
        let bytes = hasher.finalize().as_bytes();
        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes[..32]);
        BlockHash::from_bytes(arr)
    }

    /// Calculate full block hash (from flat fields)
    pub fn compute_block_hash(&self) -> BlockHash {
        Self::compute_initial_hash(self.height, &self.parent_hash, &self.proposer, self.timestamp)
    }

    /// Convert Block to BlockHeader (derive header from flat fields)
    ///
    /// ⚠️ CONSISTENCY FIX: This is the only way to get BlockHeader
    /// BlockHeader is now derived, not stored
    pub fn to_header(&self) -> BlockHeader {
        // proposer is now ValidatorId which contains PeerId directly
        let proposer_id = *self.proposer.as_peer_id();

        // Compute transaction root
        let tx_root = self.compute_tx_root();

        // Compute merkle root
        let merkle_root = self.compute_merkle_root();

        BlockHeader::new(
            self.height,
            self.timestamp,
            proposer_id,
            *self.parent_hash.as_bytes(),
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

/// Block summary for API responses (minimal data)
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockSummary {
    /// Block height
    pub height: u64,
    /// Block hash (hex string)
    pub hash: String,
    /// Proposer validator (base58)
    pub proposer_id: String,
    /// Timestamp
    pub timestamp: u64,
    /// Number of transactions
    pub transactions: usize,
    /// Total number of validators
    pub total_validators: usize,
}

impl From<&Block> for BlockSummary {
    fn from(block: &Block) -> Self {
        Self {
            height: block.height,
            hash: block.compute_block_hash().to_hex_prefix(),
            proposer_id: block.proposer.to_base58(),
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
        let parent_hash = BlockHash::genesis();
        let proposer = ValidatorId::from_peer_id(generate_peer_id());
        
        let block = Block::new(
            1,
            parent_hash,
            proposer.clone(),
            1000000,
            3,
            vec![tx],
        );

        assert_eq!(block.height, 1);
        assert_eq!(block.proposer, proposer);
        assert_eq!(block.transactions.len(), 1);
        assert!(block.hash.to_hex().starts_with("0x"));
    }

    #[test]
    fn test_block_verify_positive() {
        let tx = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let parent_hash = BlockHash::genesis();
        let proposer = ValidatorId::from_peer_id(generate_peer_id());
        
        let mut block = Block::new(
            1,
            parent_hash,
            proposer,
            1000000,
            3,
            vec![tx],
        );

        // Verificar bloque válido
        assert!(block.verify().is_ok());
    }

    #[test]
    fn test_block_verify_duplicate_nullifier() {
        let parent_hash = BlockHash::genesis();
        let proposer = ValidatorId::from_peer_id(generate_peer_id());
        
        let mut block = Block::new(
            1,
            parent_hash,
            proposer,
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
        let parent_hash = BlockHash::genesis();
        let proposer = ValidatorId::from_peer_id(generate_peer_id());
        
        let block = Block::new(
            1,
            parent_hash,
            proposer,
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
        let parent_hash = BlockHash::genesis();
        let proposer = ValidatorId::from_peer_id(generate_peer_id());
        
        let block = Block::new(
            42,
            parent_hash,
            proposer,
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
        let parent_hash = BlockHash::genesis();
        let proposer = ValidatorId::from_peer_id(generate_peer_id());
        
        let block = Block::new(
            1,
            parent_hash,
            proposer.clone(),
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
        assert_eq!(header.proposer_id, *proposer.as_peer_id());
    }

    #[test]
    fn test_block_consistency_flat_vs_header() {
        let tx = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let parent_hash = BlockHash::genesis();
        let proposer = ValidatorId::from_peer_id(generate_peer_id());
        
        let block = Block::new(
            42,
            parent_hash,
            proposer.clone(),
            2000000,
            5,
            vec![tx],
        );

        // Flat field access
        let flat_height = block.height;
        let flat_timestamp = block.timestamp;
        let flat_proposer = block.proposer;
        let flat_validators = block.total_validators;

        // Header derivation
        let header = block.to_header();

        // Header should match flat fields
        assert_eq!(header.height, flat_height);
        assert_eq!(header.timestamp, flat_timestamp);
        assert_eq!(header.total_validators, flat_validators);
        assert_eq!(header.proposer_id, *flat_proposer.as_peer_id());

        // BlockSummary from Block
        let summary = BlockSummary::from(&block);
        assert_eq!(summary.height, flat_height);
        assert_eq!(summary.timestamp, flat_timestamp);
        assert_eq!(summary.proposer_id, flat_proposer.to_base58());
    }
}
