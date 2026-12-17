//! R1CS Circuit Definitions
//!
//! Contains modular R1CS circuit definitions for transaction, vote, and block validation

pub mod block_circuit;
pub mod full_circuit;
pub mod transaction_circuit;
pub mod vote_circuit;

// Re-export circuit types
pub use block_circuit::*;
pub use full_circuit::*;
pub use transaction_circuit::*;
pub use vote_circuit::*;
