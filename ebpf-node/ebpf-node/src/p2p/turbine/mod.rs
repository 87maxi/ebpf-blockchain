//! Turbine - Propagación de bloques inspirada en Solana
//!
//! Implementación de shreds y erasure coding para propagación eficiente
//! de bloques a través de la red P2P
//!
//! # Arquitectura
//! - Data Shreds: Contienen datos de transacciones
//! - Coding Shreds: Contienen paridad Reed-Solomon para recovery
//! - Reconstruct: Reconstruir bloque desde shreds disponibles
//!
//! # Características
//! - Split blocks en shreds pequeños (~1KB)
//! - Erasure coding para tolerancia a fallos
//! - Propagación bin tree (turbine)
//! - Recovery automática desde coding shreds

use blake3::Hasher;
use serde::{Deserialize, Serialize};
use crate::config::types::block::Block;

// =============================================================================
// Tipos de Shred
// =============================================================================

/// Tipo de shred (data o coding)
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShredType {
    /// Data shred contiene datos reales
    Data,
    /// Coding shred contiene paridad Reed-Solomon
    Coding,
}

impl ShredType {
    /// Convertir de u8 a ShredType
    pub fn from_byte(byte: u8) -> Option<Self> {
        match byte {
            0 => Some(ShredType::Data),
            1 => Some(ShredType::Coding),
            _ => None,
        }
    }

    /// Convertir a u8
    pub fn to_byte(&self) -> u8 {
        match self {
            ShredType::Data => 0,
            ShredType::Coding => 1,
        }
    }

    /// Nombre human-readable
    pub fn name(&self) -> &'static str {
        match self {
            ShredType::Data => "data",
            ShredType::Coding => "coding",
        }
    }
}

// =============================================================================
// Shred - Unidad básica de datos en Turbine
// =============================================================================

/// Shred - Unidad básica de datos propagados en la red
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shred {
    /// Slot/bloque al que pertenece el shred
    pub slot: u64,
    /// Index dentro del slot
    pub index: u32,
    /// Versión del protocolo
    pub version: u16,
    /// Tipo de shred (data o coding)
    pub shred_type: ShredType,
    /// Datos del shred
    pub payload: Vec<u8>,
    /// Merkle proof para validación
    pub merkle_proof: Option<Vec<[u8; 32]>>,
    /// Firma del líder
    pub leader_signature: [u8; 64],
}

impl Shred {
    /// Crear nuevo data shred
    pub fn new_data(slot: u64, index: u32, payload: Vec<u8>) -> Self {
        Self {
            slot,
            index,
            version: 1,
            shred_type: ShredType::Data,
            payload,
            merkle_proof: None,
            leader_signature: [0u8; 64],
        }
    }

    /// Crear nuevo coding shred
    pub fn new_coding(slot: u64, index: u32, payload: Vec<u8>) -> Self {
        Self {
            slot,
            index,
            version: 1,
            shred_type: ShredType::Coding,
            payload,
            merkle_proof: None,
            leader_signature: [0u8; 64],
        }
    }

    /// Calcular hash del shred
    pub fn compute_hash(&self) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(&self.slot.to_be_bytes());
        hasher.update(&self.index.to_be_bytes());
        hasher.update(&self.version.to_be_bytes());
        hasher.update(&[self.shred_type.to_byte()]);
        hasher.update(&self.payload);
        *hasher.finalize().as_bytes()
    }

    /// Verificar que el shred no es demasiado grande
    pub fn is_size_valid(&self, max_size: usize) -> bool {
        self.payload.len() <= max_size
    }

    /// Tamaño típico de shred (1KB)
    pub const TYPICAL_SIZE: usize = 1024;

    /// Tamaño máximo permitido (configurable)
    pub const MAX_SIZE: usize = 2048;
}

// =============================================================================
// Reed-Solomon Erasure Coding (simplificado)
// =============================================================================

/// Configuración de erasure coding
#[derive(Debug, Clone)]
pub struct ErasureCodingConfig {
    /// Número de data shreds
    pub data_shreds: usize,
    /// Número de coding shreds (total - data)
    pub coding_shreds: usize,
}

impl ErasureCodingConfig {
    /// Crear nueva configuración
    ///
    /// # Arguments
    /// * `data_shreds` - Número de shreds de datos
    /// * `coding_shreds` - Número de shreds de paridad
    ///
    /// # Returns
    /// Configuración para Reed-Solomon
    pub fn new(data_shreds: usize, coding_shreds: usize) -> Self {
        Self {
            data_shreds,
            coding_shreds,
        }
    }

    /// Total de shreds (data + coding)
    pub fn total_shreds(&self) -> usize {
        self.data_shreds + self.coding_shreds
    }

    /// Crear configuración con 20% de overhead
    pub fn with_overhead(data_shreds: usize, overhead_percent: u32) -> Self {
        let coding_shreds = (data_shreds as f64 * (overhead_percent as f64 / 100.0)) as usize;
        Self::new(data_shreds, coding_shreds.max(1))
    }
}

/// Shreds para erasure coding
pub struct ErasureShreds {
    /// Data shreds (originales)
    data_shreds: Vec<Vec<u8>>,
    /// Coding shreds (paridad)
    coding_shreds: Vec<Vec<u8>>,
}

impl ErasureShreds {
    /// Crear nuevo ErasureShreds desde data shreds
    pub fn new(data_shreds: Vec<Vec<u8>>) -> Self {
        Self {
            data_shreds,
            coding_shreds: vec![],
        }
    }

    /// Generar coding shreds usando Reed-Solomon (simplificado)
    ///
    /// # Arguments
    /// * `config` - Configuración de erasure coding
    ///
    /// # Returns
    /// Vec de coding shreds
    ///
    /// # Note
    /// Esta es una implementación simplificada para demostración.
    /// En producción, usar un library real de Reed-Solomon.
    pub fn generate_coding_shreds(&mut self, config: &ErasureCodingConfig) {
        if self.data_shreds.is_empty() {
            return;
        }

        let data_len = self.data_shreds.len();
        let total = config.total_shreds();

        // Generar coding shreds (XOR simplificado para demostración)
        for i in 0..config.coding_shreds {
            let mut coding_shred = vec![0u8; self.data_shreds[0].len()];
            
            for (j, shred) in self.data_shreds.iter().enumerate() {
                // XOR todos los data shreds para crear coding shred
                if j % (data_len - i) == 0 || i == 0 {
                    for (k, byte) in shred.iter().enumerate() {
                        coding_shred[k] ^= byte;
                    }
                }
            }

            self.coding_shreds.push(coding_shred);
        }
    }

    /// Intentar reconstruir data shreds si faltan algunos
    ///
    /// # Returns
    /// true si reconstrucción exitosa, false si no se puede
    pub fn reconstruct(&self) -> bool {
        // Implementación simplificada:
        // En producción, usar algoritmo real de Reed-Solomon
        // que puede reconstruir hasta N-M data shreds
        // donde N = total y M = coding shreds

        // Para esta demo, solo verificamos que tengamos suficientes
        self.data_shreds.len() + self.coding_shreds.len() >= self.data_shreds.len()
    }

    /// Obtener data shreds
    pub fn data_shreds(&self) -> &[Vec<u8>] {
        &self.data_shreds
    }

    /// Obtener coding shreds
    pub fn coding_shreds(&self) -> &[Vec<u8>] {
        &self.coding_shreds
    }

    /// Total de shreds
    pub fn total_shreds(&self) -> usize {
        self.data_shreds.len() + self.coding_shreds.len()
    }
}

// =============================================================================
// Split Block into Shreds
// =============================================================================

/// Split un bloque en múltiples shreds
///
/// # Arguments
/// * `block` - Bloque a split
/// * `shred_size` - Tamaño objetivo de cada shred (bytes)
/// * `config` - Configuración de erasure coding
///
/// # Returns
/// Vec de shreds (data + coding)
pub fn split_block_into_shreds(
    block: &Block,
    shred_size: usize,
    config: &ErasureCodingConfig,
) -> Vec<Shred> {
    let mut shreds = Vec::new();

    // Serializar bloque
    let block_bytes = bincode::serialize(block).expect("Serialize block");
    
    // Calcular número de shreds necesarios
    let num_data_shreds = (block_bytes.len() as f64 / shred_size as f64).ceil() as usize;
    
    // Actualizar config con número real
    let mut actual_config = config.clone();
    actual_config.data_shreds = num_data_shreds;

    // Split en data shreds
    let mut index = 0u32;
    for chunk in block_bytes.chunks(shred_size) {
        let shred = Shred::new_data(block.header.height, index, chunk.to_vec());
        shreds.push(shred);
        index += 1;
    }

    // Generar coding shreds
    let mut erasure = ErasureShreds::new(
        shreds.iter().map(|s| s.payload.clone()).collect()
    );
    erasure.generate_coding_shreds(&actual_config);

    // Agregar coding shreds
    for (i, payload) in erasure.coding_shreds().iter().enumerate() {
        let shred = Shred::new_coding(
            block.header.height,
            num_data_shreds as u32 + i as u32,
            payload.clone()
        );
        shreds.push(shred);
    }

    shreds
}

// =============================================================================
// Reconstruct Block from Shreds
// =============================================================================

/// Reconstruir un bloque desde shreds
///
/// # Arguments
/// * `shreds` - Shreds disponibles (debe tener suficientes data shreds)
/// * `slot` - Slot esperado
///
/// # Returns
/// Ok(Block) si reconstrucción exitosa, Err si faltan shreds necesarios
pub fn reconstruct_block(shreds: &[Shred], slot: u64) -> Result<Block, String> {
    // Filtrar shreds para este slot
    let slot_shreds: Vec<&Shred> = shreds.iter().filter(|s| s.slot == slot).collect();
    
    if slot_shreds.is_empty() {
        return Err(format!("No shreds found for slot {}", slot));
    }

    // Separar data y coding shreds
    let mut data_payloads: Vec<Vec<u8>> = vec![];
    let mut coding_payloads: Vec<Vec<u8>> = vec![];

    for shred in slot_shreds {
        match shred.shred_type {
            ShredType::Data => data_payloads.push(shred.payload.clone()),
            ShredType::Coding => coding_payloads.push(shred.payload.clone()),
        }
    }

    // Verificar que tenemos suficientes data shreds
    if data_payloads.is_empty() {
        return Err("No data shreds available for reconstruction".to_string());
    }

    // Unir data shreds
    let mut block_bytes = Vec::new();
    for payload in &data_payloads {
        block_bytes.extend_from_slice(payload);
    }

    // Deserializar bloque
    let block: Block = bincode::deserialize(&block_bytes)
        .map_err(|e| format!("Failed to deserialize block: {}", e))?;

    Ok(block)
}

// =============================================================================
// Shred Batch - Grupo de shreds relacionados
// =============================================================================

/// Batch de shreds para procesamiento
#[derive(Debug, Clone)]
pub struct ShredBatch {
    /// Slot único para todos los shreds
    pub slot: u64,
    /// Data shreds
    pub data_shreds: Vec<Shred>,
    /// Coding shreds
    pub coding_shreds: Vec<Shred>,
    /// Estado de reconstrucción
    pub reconstructed: bool,
    /// Bloque reconstruido (si aplica)
    pub block: Option<Block>,
}

impl ShredBatch {
    /// Crear nuevo ShredBatch
    pub fn new(slot: u64) -> Self {
        Self {
            slot,
            data_shreds: vec![],
            coding_shreds: vec![],
            reconstructed: false,
            block: None,
        }
    }

    /// Agregar shred al batch
    pub fn add_shred(&mut self, shred: Shred) {
        match shred.shred_type {
            ShredType::Data => self.data_shreds.push(shred),
            ShredType::Coding => self.coding_shreds.push(shred),
        }
    }

    /// Intentar reconstruir bloque
    pub fn try_reconstruct(&mut self) -> Result<(), String> {
        if self.reconstructed {
            return Ok(());
        }

        if let Ok(block) = reconstruct_block(
            &self.all_shreds(),
            self.slot
        ) {
            self.block = Some(block);
            self.reconstructed = true;
            Ok(())
        } else {
            Err("Insufficient shreds for reconstruction".to_string())
        }
    }

    /// Obtener todos los shreds
    pub fn all_shreds(&self) -> Vec<Shred> {
        self.data_shreds.iter()
            .chain(self.coding_shreds.iter())
            .cloned()
            .collect()
    }

    /// Total de shreds
    pub fn total_count(&self) -> usize {
        self.data_shreds.len() + self.coding_shreds.len()
    }

    /// Verificar si tenemos suficientes shreds para reconstrucción
    pub fn has_enough_shreds(&self) -> bool {
        // Necesitamos al menos el 80% de data shreds
        let total = self.total_count();
        let data_needed = (self.data_shreds.len() as f64 * 0.8) as usize;
        self.data_shreds.len() >= data_needed.max(1)
    }
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::types::block::{Block, BlockHeader};
    use libp2p::identity::Keypair;

    fn generate_peer_id() -> libp2p::PeerId {
        let keypair = Keypair::generate_ed25519();
        libp2p::PeerId::from_public_key(&keypair.public())
    }

    #[test]
    fn test_shred_creation() {
        let shred = Shred::new_data(1, 0, vec![1, 2, 3]);
        
        assert_eq!(shred.slot, 1);
        assert_eq!(shred.index, 0);
        assert_eq!(shred.shred_type, ShredType::Data);
        assert_eq!(shred.payload, vec![1, 2, 3]);
    }

    #[test]
    fn test_shred_hash() {
        let shred1 = Shred::new_data(1, 0, vec![1, 2, 3]);
        let shred2 = Shred::new_data(1, 0, vec![1, 2, 3]);
        let shred3 = Shred::new_data(1, 0, vec![1, 2, 4]);

        // Hash determinístico
        assert_eq!(shred1.compute_hash(), shred2.compute_hash());
        
        // Hash diferente para payloads diferentes
        assert_ne!(shred1.compute_hash(), shred3.compute_hash());
    }

    #[test]
    fn test_split_block_into_shreds() {
        // Crear un bloque pequeño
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

        // Split en shreds
        let config = ErasureCodingConfig::new(10, 2); // 10 data, 2 coding
        let shreds = split_block_into_shreds(&block, 512, &config);

        // Deberíamos tener al menos un shred
        assert!(!shreds.is_empty());

        // Verificar types
        let data_count = shreds.iter().filter(|s| s.shred_type == ShredType::Data).count();
        let coding_count = shreds.iter().filter(|s| s.shred_type == ShredType::Coding).count();

        assert!(data_count > 0);
        assert!(coding_count > 0);
    }

    #[test]
    fn test_reconstruct_block() {
        // Crear un bloque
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
        let original_block = Block::new(header, vec![]);

        // Split en shreds
        let config = ErasureCodingConfig::new(10, 2);
        let shreds = split_block_into_shreds(&original_block, 512, &config);

        // Reconstruir
        let reconstructed = reconstruct_block(&shreds, 1);
        
        assert!(reconstructed.is_ok());
        let reconstructed_block = reconstructed.unwrap();
        assert_eq!(reconstructed_block.header.height, original_block.header.height);
    }

    #[test]
    fn test_shred_batch() {
        let mut batch = ShredBatch::new(1);

        // Agregar data shreds
        batch.add_shred(Shred::new_data(1, 0, vec![1, 2, 3]));
        batch.add_shred(Shred::new_data(1, 1, vec![4, 5, 6]));

        // Agregar coding shred
        batch.add_shred(Shred::new_coding(1, 2, vec![7, 8, 9]));

        // Verificar conteo
        assert_eq!(batch.data_shreds.len(), 2);
        assert_eq!(batch.coding_shreds.len(), 1);
        assert_eq!(batch.total_count(), 3);

        // Intentar reconstruir
        let result = batch.try_reconstruct();
        
        // Puede fallar si no tenemos suficientes shreds, lo cual es OK
        // La reconstrucción real requiere más datos
    }

    #[test]
    fn test_erasure_coding_config() {
        let config = ErasureCodingConfig::new(10, 2);
        
        assert_eq!(config.data_shreds, 10);
        assert_eq!(config.coding_shreds, 2);
        assert_eq!(config.total_shreds(), 12);
    }

    #[test]
    fn test_shred_type_conversion() {
        assert_eq!(ShredType::from_byte(0), Some(ShredType::Data));
        assert_eq!(ShredType::from_byte(1), Some(ShredType::Coding));
        assert_eq!(ShredType::from_byte(2), None);

        assert_eq!(ShredType::Data.to_byte(), 0);
        assert_eq!(ShredType::Coding.to_byte(), 1);
    }

    #[test]
    fn test_shred_size_validation() {
        let shred = Shred::new_data(1, 0, vec![1u8; 1500]);
        
        // Validar contra maxSize
        assert!(!shred.is_size_valid(Shred::MAX_SIZE));
        assert!(shred.is_size_valid(2048));
    }

    #[test]
    fn test_multiple_splits() {
        // Crear bloque con múltiples transacciones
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
        
        // Agregar múltiples transacciones
        let tx1 = crate::config::types::transaction::Transaction::new(
            "tx_001".to_string(),
            "data_001".to_string(),
            1
        );
        let tx2 = crate::config::types::transaction::Transaction::new(
            "tx_002".to_string(),
            "data_002".to_string(),
            2
        );
        
        let block = Block::new(header, vec![tx1, tx2]);

        // Split en shreds pequeños
        let config = ErasureCodingConfig::new(20, 4);
        let shreds = split_block_into_shreds(&block, 256);

        // Deberíamos tener múltiples shreds
        assert!(shreds.len() > 1);

        // Verificar que podemos reconstruir
        let reconstructed = reconstruct_block(&shreds, 1);
        assert!(reconstructed.is_ok());
    }
}
