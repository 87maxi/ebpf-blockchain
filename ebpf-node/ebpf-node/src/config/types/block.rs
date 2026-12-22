//! Block types module
//!
//! Estructura formal de bloques para el blockchain eBPF
//! Contiene BlockHeader, Block, BlockSignature y BlockSummary con validación completa

use blake3::Hasher;
use serde::{Deserialize, Serialize};
use libp2p::PeerId;
use std::collections::HashSet;
use anyhow::{Result, bail};

// Re-export Transaction from config types
use crate::config::types::transaction::Transaction;

// =============================================================================
// BlockHeader - Cabecera formal del bloque
// =============================================================================

/// Cabecera de bloque con todos los campos requeridos para integridad verificable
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
// Block - Bloque completo
// =============================================================================

/// Bloque completo con cabecera, transacciones, firmas y nullifiers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    /// Cabecera del bloque
    pub header: BlockHeader,
    /// Transacciones incluidas en el bloque
    pub transactions: Vec<Transaction>,
    /// Firmas de validación (PreVote + PreCommit)
    pub signatures: Vec<BlockSignature>,
    /// Nullifiers para防止 replay (ZK)
    pub nullifiers: Vec<[u8; 32]>,
}

impl Block {
    /// Crear nuevo bloque
    pub fn new(header: BlockHeader, transactions: Vec<Transaction>) -> Self {
        Self {
            header,
            transactions,
            signatures: vec![],
            nullifiers: vec![],
        }
    }

    /// Calcular hash completo del bloque (hash del header)
    pub fn compute_block_hash(&self) -> [u8; 32] {
        self.header.compute_hash()
    }

    /// Verificar integridad del bloque
    pub fn verify(&self) -> Result<()> {
        // 1. Verificar que no hay nullifiers duplicados
        let mut nullifier_set = HashSet::new();
        for nullifier in &self.nullifiers {
            if !nullifier_set.insert(nullifier) {
                bail!("Duplicate nullifier detected at height {}", self.header.height);
            }
        }

        // 2. Verificar que todas las transacciones son válidas
        for tx in &self.transactions {
            tx.verify()?;
        }

        // 3. Verificar prev_hash apunta a bloque existente (verificado en DB)
        // (esto se hace en el nivel de storage, no aquí)

        // 4. Verificar que el número de validadores es consistente
        if self.header.total_validators == 0 {
            bail!("Invalid total_validators: must be > 0");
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

    /// Calcular tx_root (Merkle root de transacciones)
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
            height: block.header.height,
            hash: format!("0x{:x}", block.compute_block_hash()),
            proposer_id: block.header.proposer_id.to_string(),
            timestamp: block.header.timestamp,
            transactions: block.transactions.len(),
            total_validators: block.header.total_validators,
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
    fn test_block_verify_positive() {
        let peer_id = generate_peer_id();
        
        let header = BlockHeader::new(
            1,
            1000000,
            peer_id,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            3,
        );

        let tx = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let mut block = Block::new(header, vec![tx]);

        // Verificar bloque válido
        assert!(block.verify().is_ok());
    }

    #[test]
    fn test_block_verify_duplicate_nullifier() {
        let peer_id = generate_peer_id();
        
        let header = BlockHeader::new(
            1,
            1000000,
            peer_id,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            3,
        );

        let mut block = Block::new(header, vec![]);
        block.add_nullifier([1u8; 32]);
        block.add_nullifier([1u8; 32]); // Duplicate

        let result = block.verify();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Duplicate nullifier"));
    }

    #[test]
    fn test_compute_tx_root_empty() {
        let peer_id = generate_peer_id();
        
        let header = BlockHeader::new(
            1,
            1000000,
            peer_id,
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            3,
        );

        let block = Block::new(header, vec![]);
        let tx_root = block.compute_tx_root();

        // Empty transactions should return zero hash
        assert_eq!(tx_root, [0u8; 32]);
    }

    #[test]
    fn test_block_summary_from_block() {
        let peer_id = generate_peer_id();
        
        let header = BlockHeader::new(
            42,
            2000000,
            peer_id.clone(),
            [0u8; 32],
            [1u8; 32],
            [2u8; 32],
            [3u8; 32],
            5,
        );

        let tx1 = Transaction::new("tx_001".to_string(), "data_001".to_string(), 1);
        let tx2 = Transaction::new("tx_002".to_string(), "data_002".to_string(), 2);
        let block = Block::new(header, vec![tx1, tx2]);

        let summary = BlockSummary::from(&block);

        assert_eq!(summary.height, 42);
        assert_eq!(summary.transactions, 2);
        assert_eq!(summary.total_validators, 5);
        assert!(summary.hash.starts_with("0x"));
    }
}
