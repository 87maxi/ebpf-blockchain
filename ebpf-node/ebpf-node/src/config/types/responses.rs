//! API response types module
//! Contains all API response structures

use libp2p::PeerId;
use serde::{Deserialize, Serialize};

// =============================================================================
// Network & Gossip Configuration
// =============================================================================

/// Network configuration response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct NetworkConfigResponse {
    pub bootnodes: Vec<String>,
    pub listen_address: String,
    pub max_peers: usize,
    pub gossipsub_enabled: bool,
    pub gossipsub_params: GossipsubParams,
}

/// Gossipsub parameters
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct GossipsubParams {
    pub fanout_ttl: u64,
    pub heartbeat_interval: u64,
    pub gossip_lazy: bool,
    pub history_length: usize,
    pub history_gossip: usize,
}

// =============================================================================
// Node Info Response
// =============================================================================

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
    #[serde(with = "hex")]
    pub peer_id_bytes: [u8; 32],
    pub address: String,
    pub transport: String,
    pub latency_ms: f64,
    pub reputation: f64,
    pub is_validator: bool,
    pub connected_since: String,
    pub messages_sent: u64,
    pub messages_received: u64,
}

// =============================================================================
// Transaction Responses
// =============================================================================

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
    #[serde(with = "hex")]
    pub hash: [u8; 32],
    pub data: String,
    pub nonce: u64,
    pub status: String,
    pub block_number: Option<u64>,
    pub confirmations: u64,
    pub timestamp: u64,
}

// =============================================================================
// Block Responses
// =============================================================================

/// Block list response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockListResponse {
    pub blocks: Vec<BlockSummary>,
    pub total: usize,
}

/// Block summary
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct BlockSummary {
    pub height: u64,
    pub hash: String,
    pub proposer: String,
    pub timestamp: u64,
    pub transactions: usize,
    pub total_validators: usize,
}

// =============================================================================
// Security Responses
// =============================================================================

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

// =============================================================================
// Health & Sync Responses
// =============================================================================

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

/// Sync request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRequest;

/// Sync response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncResponse {
    pub transactions: Vec<Transaction>,
}

// =============================================================================
// Error Response
// =============================================================================

/// Error response
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ErrorResponse {
    pub error: String,
    pub message: String,
    pub code: String,
    pub timestamp: String,
}
