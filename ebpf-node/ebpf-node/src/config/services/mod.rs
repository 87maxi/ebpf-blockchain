//! Node Services - Specialized modular components
//!
//! This module decomposes the monolithic NodeState into specialized services:
//! - `identity`: Node identity and cryptographic keys
//! - `storage`: Block storage and database operations
//! - `security`: Security services (peer store, replay/sybil/eclipse protection)
//! - `consensus`: Consensus coordination and validator management
//! - `metrics`: Node metrics and counters

pub mod consensus;
pub mod identity;
pub mod metrics;
pub mod security;
pub mod storage;

pub use consensus::ConsensusCoordinator;
pub use identity::NodeIdentity;
pub use metrics::NodeMetrics;
pub use security::SecurityServices;
pub use storage::BlockStorage;

// Re-export for backward compatibility during transition
pub use super::NodeState;
