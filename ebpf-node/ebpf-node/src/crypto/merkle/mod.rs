//! Merkle Tree module para ZK-SNARK
//!
//! Implementación de árboles Merkle incrementales con:
//! - O(log N) updates
//! - Proof generation y verification
//! - Integration con circuitos ZK

pub mod incremental_tree;

// Re-exports
pub use incremental_tree::*;
