//! Crypto Module - FHE, ZK-SNARK y Hashing
//!
//! Implementación completa de criptografía para el blockchain eBPF:
//! - FHE (Fully Homomorphic Encryption) para privacidad P2P - ⚠️ EXPERIMENTAL
//! - ZK-SNARK (arkworks) para pruebas de conocimiento cero - ⚠️ EXPERIMENTAL (NOT COMPLETE)
//! - Merkle Trees para inclusion proofs - ✅ PRODUCTION READY
//! - Poseidon Hash para circuitos ZK - ⚠️ EXPERIMENTAL
//! - Hashing BLAKE3 para integridad verificable - ✅ PRODUCTION READY
//!
//! **PRODUCTION HASHING:** SHA-256/BLAKE3 se utilizan para block hashing
//! **EXPERIMENTAL:** FHE, ZK-SNARK, Poseidon son para investigación/phase 2

pub mod fhe;
pub mod keygen;
pub mod encrypt;
pub mod decrypt;
pub mod homomorphic;
pub mod types;
pub mod threshold;
pub mod security;
// ⚠️ ARKWORKS - EXPERIMENTAL, NOT FOR PRODUCTION
// pub mod arkworks;
pub mod hash;
pub mod merkle;
pub mod poseidon;

// Re-exports
pub use fhe::FheEngine;
pub use keygen::KeyManager;
pub use types::*;
pub use threshold::{ThresholdDecryption, ThresholdParams, DecryptionShare};
pub use threshold::{ProxyReEncryption, ReEncryptionToken};
pub use security::{SecurityParameters, SecurityAuditor, SecurityStatistics};
pub use security::{SecureRng, OperationTimer, constant_time_compare};

// ZK-SNARK re-exports - DISABLED UNTIL IMPLEMENTATION COMPLETE
// pub use arkworks::*;

// Hash exports
pub use hash::{Blake3Hasher, Hashable};

// Merkle Tree exports
pub use merkle::{IncrementalMerkleTree, MerkleProof, MerkleCircuitWitness};

// Poseidon exports
pub use poseidon::{poseidon_hash, PoseidonInput, PoseidonGadget};
