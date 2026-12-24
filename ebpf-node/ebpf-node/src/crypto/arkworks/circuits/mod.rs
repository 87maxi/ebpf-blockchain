//! R1CS Circuit Definitions
//!
//! Contains modular R1CS circuit definitions for transaction, vote, and block validation
//!
//! NOTE: Full ZK-SNARK circuit implementation is still in development.
//! See individual circuit modules for status and TODO notes.

pub mod block_circuit;
pub mod full_circuit;
pub mod transaction_circuit;
pub mod vote_circuit;

// Re-export circuit types
pub use block_circuit::*;
pub use full_circuit::*;
pub use transaction_circuit::*;
pub use vote_circuit::*;

// Re-export full circuit utility functions
pub use full_circuit::{
    calculate_quorum_threshold_zk,
    verify_quorum_reached,
};
