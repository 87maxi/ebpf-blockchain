//! Crypto Module - FHE, ZK-SNARK y Hashing
//!
//! Implementación completa de criptografía para el blockchain eBPF:
//! - FHE (Fully Homomorphic Encryption) para privacidad P2P
//! - ZK-SNARK (arkworks) para pruebas de conocimiento cero
//! - Hashing BLAKE3 para integridad verificable

pub mod fhe;
pub mod keygen;
pub mod encrypt;
pub mod decrypt;
pub mod homomorphic;
pub mod types;
pub mod threshold;
pub mod security;
pub mod arkworks;
pub mod hash;

// Re-exports
pub use fhe::FheEngine;
pub use keygen::KeyManager;
pub use types::*;
pub use threshold::{ThresholdDecryption, ThresholdParams, DecryptionShare};
pub use threshold::{ProxyReEncryption, ReEncryptionToken};
pub use security::{SecurityParameters, SecurityAuditor, SecurityStatistics};
pub use security::{SecureRng, OperationTimer, constant_time_compare};

// arkworks re-exports
pub use arkworks::*;

// Hash exports
pub use hash::{Blake3Hasher, Hashable};
