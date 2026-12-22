//! Hashing utilities using BLAKE3
//!
//! BLAKE3 es significativamente más rápido que SHA-256 (~5-10x) y resistente
//! a length extension attacks. Se usa para:
//! - Hash de bloques
//! - Hash de transacciones  
//! - Message authentication
//! - Merkle tree calculations

use blake3::Hasher;

/// Hasher BLAKE3 para todos los componentes del sistema
pub struct Blake3Hasher;

impl Blake3Hasher {
    /// Hashear datos simples
    ///
    /// # Arguments
    /// * `data` - Slice de datos a hashear
    ///
    /// # Returns
    /// Hash de 32 bytes como array
    pub fn hash(data: &[u8]) -> [u8; 32] {
        let hash = blake3::hash(data);
        *hash.as_bytes()
    }

    /// Hashear múltiples chunks (para árboles Merkle y combinaciones)
    ///
    /// # Arguments
    /// * `chunks` - Slice de slices de datos a hashear
    ///
    /// # Returns
    /// Hash de 32 bytes como array
    pub fn hash_multiple(chunks: &[&[u8]]) -> [u8; 32] {
        let mut hasher = Hasher::new();
        for chunk in chunks {
            hasher.update(chunk);
        }
        *hasher.finalize().as_bytes()
    }

    /// Hash con salt (para passwords o derivación de claves)
    ///
    /// # Arguments
    /// * `data` - Datos a hashear
    /// * `salt` - Salt para prevenir rainbow tables
    ///
    /// # Returns
    /// Hash de 32 bytes como array
    pub fn hash_with_salt(data: &[u8], salt: &[u8]) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(salt);
        hasher.update(data);
        *hasher.finalize().as_bytes()
    }

    /// Hash serializado con bincode (para objetos complejos)
    ///
    /// # Arguments
    /// * `obj` - Objeto serializable con bincode
    ///
    /// # Returns
    /// Hash de 32 bytes como array
    ///
    /// # Errors
    /// Retorna error si la serialización falla
    pub fn hash_serialized<T: serde::Serialize>(obj: &T) -> Result<[u8; 32], bincode::Error> {
        let bytes = bincode::serialize(obj)?;
        Ok(Self::hash(&bytes))
    }
}

/// Trait para objetos que pueden ser hashados
pub trait Hashable {
    /// Calcular hash del objeto
    fn compute_hash(&self) -> [u8; 32];
}

// =============================================================================
// Hashable implementations for core types
// =============================================================================

impl Hashable for crate::config::types::block::BlockHeader {
    fn compute_hash(&self) -> [u8; 32] {
        self.compute_hash()
    }
}

impl Hashable for crate::config::types::block::Block {
    fn compute_hash(&self) -> [u8; 32] {
        self.compute_block_hash()
    }
}

// =============================================================================
// Benchmark
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_blake3_hash_deterministic() {
        let data = b"test data";
        let hash1 = Blake3Hasher::hash(data);
        let hash2 = Blake3Hasher::hash(data);
        assert_eq!(hash1, hash2, "Hash debe ser determinístico");
    }

    #[test]
    fn test_blake3_hash_multiple() {
        let chunk1 = b"chunk1";
        let chunk2 = b"chunk2";
        
        let hash1 = Blake3Hasher::hash_multiple(&[chunk1, chunk2]);
        let hash2 = Blake3Hasher::hash_multiple(&[chunk1, chunk2]);
        
        assert_eq!(hash1, hash2, "Hash múltiple debe ser determinístico");
    }

    #[test]
    fn test_blake3_hash_with_salt() {
        let data = b"secret";
        let salt1 = b"salt1";
        let salt2 = b"salt2";

        let hash1 = Blake3Hasher::hash_with_salt(data, salt1);
        let hash2 = Blake3Hasher::hash_with_salt(data, salt2);

        assert_ne!(hash1, hash2, "Hash con diferentes salts debe ser diferente");
    }

    #[test]
    fn test_blake3_hash_serialized() {
        #[derive(serde::Serialize)]
        struct TestData {
            value: u64,
            name: String,
        }

        let obj = TestData {
            value: 42,
            name: "test".to_string(),
        };

        let hash1 = Blake3Hasher::hash_serialized(&obj).expect("Serialize");
        let hash2 = Blake3Hasher::hash_serialized(&obj).expect("Serialize");

        assert_eq!(hash1, hash2, "Hash serializado debe ser determinístico");
    }
}
