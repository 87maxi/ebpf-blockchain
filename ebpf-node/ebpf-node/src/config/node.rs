//! Node configuration and shared state
//!
//! This module provides the core types and state management for the eBPF blockchain node.
//! It has been restructured into modular components for better maintainability:
//! - types/: Transaction, Vote, Block, Checkpoint types
//! - state/: NodeState implementation
//! - api/: API response types

pub mod types;
pub mod state;

// =============================================================================
// Configuration Constants
// =============================================================================

/// Default ports for node services
pub const DEFAULT_METRICS_PORT: u16 = 9090;
pub const DEFAULT_RPC_PORT: u16 = 8080;
pub const DEFAULT_WS_PORT: u16 = 9092;
pub const DEFAULT_P2P_PORT: u16 = 50000;

/// Fallback ports for metrics server
pub const METRICS_FALLBACK_PORTS: &[u16] = &[9091, 9092, 8080, 3000];

/// Fallback ports for RPC server
pub const RPC_FALLBACK_PORTS: &[u16] = &[9092, 8080, 3000, 8081];

/// Get port from environment variable or use default
///
/// # Arguments
/// * `var_name` - Environment variable name (e.g., "METRICS_PORT")
/// * `default` - Default value if env var is not set or invalid
///
/// # Returns
/// Port number from environment or default value
pub fn get_port_from_env(var_name: &str, default: u16) -> u16 {
    std::env::var(var_name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

// =============================================================================
// Re-export types
// =============================================================================

pub use types::{Transaction, NetworkMessage, Vote, SignedVote, Block, Checkpoint, SlashingEvent};
pub use types::{NONCE_MAX_AGE_SECS, NONCE_KEY_PREFIX, PROCESSED_TX_PREFIX, CHECKPOINT_INTERVAL};
pub use state::NodeState;
pub use types::{
    NodeInfoResponse, PeerListResponse, PeerDetail, TransactionCreateResponse,
    TransactionGetResponse, BlockListResponse, SecurityListResponse, SecurityActionResponse,
    HealthResponse, ErrorResponse, BlockSummary, SyncRequest, SyncResponse
};
