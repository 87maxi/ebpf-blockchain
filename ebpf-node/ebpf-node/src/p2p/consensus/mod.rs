//! Consensus module
//! Handles consensus logic including quorum and timeout management

pub mod quorum;
pub mod timeout;

// Re-export main functions
pub use quorum::*;
pub use timeout::*;
