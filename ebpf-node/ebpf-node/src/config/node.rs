//! Node configuration and shared state
//!
//! This module provides the core types and state management for the eBPF blockchain node.
//! It has been restructured into modular components for better maintainability:
//! - types/: Transaction, Vote, Block, Checkpoint types
//! - state/: NodeState implementation
//! - api/: API response types

// Re-export types from submodules
// types moved to config/types
// pub mod types;

// Re-export state
// state moved to config/state
// pub mod state;

// Legacy compatibility - re-export main types from old location
// Temporarily removed: state module
// pub use state::NodeState;
// types moved
// pub use types::{Block, Checkpoint, NetworkMessage, SignedVote, SlashingEvent, Transaction, Vote};
// types moved
// pub use types::{
    BlockListResponse, BlockSummary, ErrorResponse, HealthResponse, NodeInfoResponse, PeerDetail,
    PeerListResponse, SecurityActionResponse, SecurityListResponse, TransactionCreateResponse,
    TransactionGetResponse,
};
// types moved
// pub use types::{CHECKPOINT_INTERVAL, NONCE_KEY_PREFIX, NONCE_MAX_AGE_SECS, PROCESSED_TX_PREFIX};

// Configuration types
use libp2p::Multiaddr;
use serde::{Deserialize, Serialize};

/// Node configuration with ports from environment variables
#[derive(Clone, Debug)]
pub struct NodeConfig {
    pub iface: String,
    pub network_p2p_port: u16,
    pub metrics_port: u16,
    pub rpc_port: u16,
    pub ws_port: u16,
}

/// Helper function to get port from environment variable
pub fn get_port_from_env(key: &str, default: u16) -> u16 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// Get current Unix timestamp in seconds
pub fn get_current_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_else(|_| 0)
}

/// Get current timestamp in ISO 8601 format
pub fn get_current_timestamp_iso() -> String {
    format_iso_timestamp(get_current_timestamp())
}

/// Format Unix timestamp to ISO 8601
pub fn format_iso_timestamp(secs: u64) -> String {
    let date = chrono::DateTime::from_timestamp(secs as i64, 0)
        .unwrap_or_else(|| chrono::DateTime::UNIX_EPOCH);
    date.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

// Error response helpers
use axum::http::StatusCode;

pub fn error_response(
    status: StatusCode,
    error: &str,
    message: &str,
    code: &str,
) -> (StatusCode, axum::Json<ErrorResponse>) {
    let resp = ErrorResponse {
        error: error.to_string(),
        message: message.to_string(),
        code: code.to_string(),
        timestamp: get_current_timestamp_iso(),
    };
    (status, axum::Json(resp))
}

pub fn tx_create_error(
    status: StatusCode,
    error: &str,
    message: &str,
    code: &str,
) -> (StatusCode, axum::Json<TransactionCreateResponse>) {
    let resp = TransactionCreateResponse {
        hash: String::new(),
        status: error.to_string(),
        block_number: None,
        timestamp: get_current_timestamp_iso(),
        nonce: 0,
    };
    (status, axum::Json(resp))
}

pub fn tx_get_error(
    status: StatusCode,
    error: &str,
    message: &str,
    code: &str,
) -> (StatusCode, axum::Json<TransactionGetResponse>) {
    let resp = TransactionGetResponse {
        id: String::new(),
        hash: String::new(),
        data: message.to_string(),
        nonce: 0,
        status: error.to_string(),
        block_number: None,
        confirmations: 0,
        timestamp: get_current_timestamp(),
    };
    (status, axum::Json(resp))
}

pub fn block_error(
    status: StatusCode,
    error: &str,
    message: &str,
    code: &str,
) -> (StatusCode, axum::Json<serde_json::Value>) {
    (
        status,
        axum::Json(serde_json::json!({
            "error": error,
            "message": message,
            "code": code,
        })),
    )
}

pub fn security_action_error(
    status: StatusCode,
    error: &str,
    message: &str,
    code: &str,
) -> (StatusCode, axum::Json<SecurityActionResponse>) {
    let resp = SecurityActionResponse {
        success: false,
        ip: String::new(),
        action: error.to_string(),
    };
    (status, axum::Json(resp))
}

// Sync types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRequest;

impl SyncRequest {
    pub fn protocol() -> &'static str {
        "/ebpf-blockchain/sync/1.0.0"
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResponse {
    pub transactions: Vec<Transaction>,
}

/// Get IP address from multiaddr
pub fn get_ip_from_multiaddr(addr: &Multiaddr) -> Option<std::net::Ipv4Addr> {
    for component in addr.iter() {
        if let libp2p::multiaddr::Protocol::Ip4(ip) = component {
            return Some(ip);
        }
    }
    None
}
