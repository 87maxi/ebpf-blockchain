//! API response types module
//! Contains all API response structures

use serde::{Deserialize, Serialize};

/// Node info response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NodeInfoResponse {
    pub node_id: String,
    pub version: String,
    pub uptime_seconds: u64,
    pub peers_connected: usize,
    pub blocks_proposed: u64,
    pub blocks_validated: u64,
    pub transactions_processed: u64,
    pub current_height: u64,
    pub is_validator: bool,
    pub stake: u64,
    pub reputation_score: f64,
}

/// Peer list response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PeerListResponse {
    pub peers: Vec<PeerDetail>,
    pub total: usize,
}

/// Peer detail
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PeerDetail {
    pub peer_id: String,
    pub address: String,
    pub transport: String,
    pub latency_ms: f64,
    pub reputation: f64,
    pub is_validator: bool,
    pub connected_since: String,
    pub messages_sent: u64,
    pub messages_received: u64,
}

/// Transaction create response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TransactionCreateResponse {
    pub hash: String,
    pub status: String,
    pub block_number: Option<u64>,
    pub timestamp: String,
    pub nonce: u64,
}

/// Transaction get response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct TransactionGetResponse {
    pub id: String,
    pub hash: String,
    pub data: String,
    pub nonce: u64,
    pub status: String,
    pub block_number: Option<u64>,
    pub confirmations: u64,
    pub timestamp: u64,
}

/// Block list response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockListResponse {
    pub blocks: Vec<BlockSummary>,
    pub total: usize,
}

/// Security list response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SecurityListResponse {
    pub entries: Vec<SecurityEntry>,
    pub total: usize,
}

/// Security entry
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SecurityEntry {
    pub ip: String,
    pub peer_id: Option<String>,
    pub reason: String,
    pub added_at: u64,
    pub duration_hours: u64,
}

/// Security action response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SecurityActionResponse {
    pub success: bool,
    pub ip: String,
    pub action: String,
}

/// Health response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HealthResponse {
    pub status: String,
    pub uptime_seconds: u64,
    pub version: String,
    pub checks: HealthChecks,
}

/// Health checks
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HealthChecks {
    pub service: String,
    pub database: String,
    pub network: String,
    pub consensus: String,
}

/// Error response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    pub code: String,
    pub timestamp: String,
}
