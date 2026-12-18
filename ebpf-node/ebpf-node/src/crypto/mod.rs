//! FHE Crypto Module - PoC de Red
//!
//! Fully Homomorphic Encryption implementation using RLWE (Ring-LWE)
//! Investigación de privacidad en mensajes P2P y consenso
//!
//! # Features
//! - Encriptación/Desencriptación de mensajes P2P
//! - Votos encriptados para consenso anónimo
//! - Operaciones homomórficas básicas (Add, Mul)
//! - Threshold decryption (multi-party)
//! - Proxy re-encryption
//! - Security hardening
//!
//! # Parámetros de PoC
//! - Polynomial degree: 1024
//! - Coefficient modulus: 2^50
//! - Security level: 80 bits

pub mod fhe;
pub mod keygen;
pub mod encrypt;
pub mod decrypt;
pub mod homomorphic;
pub mod types;
pub mod threshold;
pub mod security;
pub mod arkworks;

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
