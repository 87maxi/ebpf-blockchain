//! Node Services - Specialized modular components
//!
//! This module decomposes the monolithic NodeState into specialized services:
//! - `identity`: Node identity and cryptographic keys
//! - `storage`: Block storage and database operations
//! - `security`: Security services (peer store, replay/sybil/eclipse protection)
//! - `consensus`: Consensus coordination and validator management
//! - `metrics`: Node metrics and counters

pub mod identity;
pub mod storage;
pub mod security;
pub mod consensus;
pub mod metrics;

pub use identity::NodeIdentity;
pub use storage::BlockStorage;
pub use security::SecurityServices;
pub use consensus::ConsensusCoordinator;
pub use metrics::NodeMetrics;

// Re-export for backward compatibility during transition
pub use super::NodeState;
