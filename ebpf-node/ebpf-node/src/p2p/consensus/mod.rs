//! P2P Consensus - Proof of Stake 2/3 Consensus Engine
//!
//! Modular implementation of Tendermint-like consensus with dynamic quorum
//! Split into multiple files for better organization and maintainability

pub mod state;      // Consensus state machine
pub mod engine;     // Main consensus engine
pub mod quorum;     // Quorum calculation and verification
pub mod timeout;    // Timeout management
pub mod view;       // View change mechanism

// Re-exports
pub use state::{ConsensusState, ConsensusStateMachine};
pub use engine::ConsensusEngine;
pub use quorum::{QuorumCalculator, QuorumConfig};
pub use timeout::TimeoutManager;
pub use view::ViewChangeHandler;
