//! Arkworks R1CS Constraint Systems
//!
//! This module provides R1CS (Rank-1 Constraint System) implementations
//! for zk-SNARK circuits. Base for Groth16 and Plonk protocols.

pub mod builders;
pub mod circuits;
pub mod primitives;

// Re-export main types
pub use builders::*;
pub use circuits::*;
pub use primitives::*;
