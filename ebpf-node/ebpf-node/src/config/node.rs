//! Node configuration and shared state
//!
//! This module provides the core types and state management for the eBPF blockchain node.
//! It has been restructured into modular components for better maintainability:
//! - types/: Transaction, Vote, Block, Checkpoint types
//! - state/: NodeState implementation
//! - api/: API response types

pub mod state;
pub mod types;

// =============================================================================
// NodeConfig - Node configuration structure
// =============================================================================

use std::path::PathBuf;

/// Node configuration
///
/// Central configuration for all node settings
#[derive(Debug, Clone)]
pub struct NodeConfig {
    /// Network interface (e.g., eth0, docker0)
    pub iface: String,
    /// P2P network port
    pub network_p2p_port: u16,
    /// Prometheus metrics port
    pub metrics_port: u16,
    /// REST API port
    pub rpc_port: u16,
    /// WebSocket port
    pub ws_port: u16,
    /// Data directory path (optional, defaults to ./data/<hostname>)
    pub data_dir: Option<PathBuf>,
}

impl NodeConfig {
    /// Create default NodeConfig
    pub fn new(
        iface: String,
        network_p2p_port: u16,
        metrics_port: u16,
        rpc_port: u16,
        ws_port: u16,
    ) -> Self {
        Self {
            iface,
            network_p2p_port,
            metrics_port,
            rpc_port,
            ws_port,
            data_dir: None,
        }
    }
}

use crate::config::constants::{
    DEFAULT_METRICS_PORT, DEFAULT_P2P_PORT, DEFAULT_RPC_PORT, DEFAULT_WS_PORT,
    METRICS_FALLBACK_PORT_SEQUENCE, RPC_FALLBACK_PORT_SEQUENCE,
};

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

pub use state::NodeState;
pub use types::{
    Block, BlockListResponse, BlockSummary, Checkpoint, ErrorResponse, HealthResponse,
    NetworkMessage, NodeInfoResponse, PeerDetail, PeerListResponse, SecurityActionResponse,
    SecurityListResponse, SignedVote, SlashingEvent, SyncRequest, SyncResponse, Transaction,
    TransactionCreateResponse, TransactionGetResponse, Vote, CHECKPOINT_INTERVAL, NONCE_KEY_PREFIX,
    NONCE_MAX_AGE_SECS, PROCESSED_TX_PREFIX,
};

// =============================================================================
// Helper Functions
// =============================================================================

/// Get current Unix timestamp in seconds
pub fn get_current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Format timestamp as ISO 8601 string
pub fn format_iso_timestamp(timestamp: u64) -> String {
    // Simple ISO 8601 format without chrono dependency
    let dt = chrono::DateTime::from_timestamp(timestamp as i64, 0)
        .unwrap_or_else(|| chrono::DateTime::from_timestamp(0, 0).unwrap());
    dt.to_rfc3339()
}
