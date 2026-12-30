// ============================================================================
// eBPF Blockchain Node - Configuration Constants
// ============================================================================
// Central configuration constants for the eBPF blockchain node
// ============================================================================

// =============================================================================
// Security Parameters
// =============================================================================

// Nonce expiration time in seconds (prevents replay attacks)
pub const NONCE_MAX_AGE_SECS: u64 = 300;

// Nonce key prefix for RocksDB storage
pub const NONCE_KEY_PREFIX: &str = "nonce:";

// Processed transaction prefix for RocksDB storage
pub const PROCESSED_TX_PREFIX: &str = "processed_tx:";

// Checkpoint interval in blocks
pub const CHECKPOINT_INTERVAL: u64 = 100;

// =============================================================================
// Network Parameters
// =============================================================================

// Kademlia publication interval in seconds
pub const KADEMLIA_PUBLICATION_INTERVAL_SECS: u64 = 60;

// Kademlia provider publication interval in seconds
pub const KADEMLIA_PROVIDER_PUBLICATION_INTERVAL_SECS: u64 = 3600;

// Connection retry count
pub const CONNECTION_RETRIES: u32 = 10;

// Connection retry interval in seconds
pub const CONNECTION_RETRY_INTERVAL: u64 = 30;

// Idle connection timeout in seconds
pub const IDLE_CONNECTION_TIMEOUT_SECS: u64 = 120;

// =============================================================================
// Consensus Parameters
// =============================================================================

// Sybil protection: max connections per IP
pub const SYBIL_MAX_CONNECTIONS_PER_IP: u32 = 3;

// Consensus round timeout in seconds
pub const CONSENSUS_ROUND_TIMEOUT_SECS: u64 = 30;

// =============================================================================
// Key Management Parameters
// =============================================================================

// Key rotation interval (in operations before rotation)
pub const KEY_ROTATION_INTERVAL: u64 = 1000;

// =============================================================================
// Identity & Persistence
// =============================================================================

// Default identity key path
pub const IDENTITY_KEY_PATH: &str = "/var/lib/ebpf-blockchain/identity.key";

// Development mode flag (relaxed security for testing)
pub const DEV_MODE: bool = false;

// =============================================================================
// API Defaults
// =============================================================================

// Default API ports
pub const DEFAULT_METRICS_PORT: u16 = 9090;
pub const DEFAULT_RPC_PORT: u16 = 8080;
pub const DEFAULT_WS_PORT: u16 = 9092;
pub const DEFAULT_P2P_PORT: u16 = 50000;

// Metrics fallback ports sequence (tried in order if primary fails)
pub const METRICS_FALLBACK_PORTS: &[u16] = &[9091, 9092, 8080, 3000];

// RPC fallback ports sequence (tried in order if primary fails)
pub const RPC_FALLBACK_PORTS: &[u16] = &[9092, 8080, 3000, 8081];

// =============================================================================
// Environment Variable Names (Phases 3-4 Implementation)
// =============================================================================

// Network interface configuration
pub const EBPF_NETWORK_INTERFACE: &str = "EBPF_NETWORK_INTERFACE";
pub const XDP_ATTACH_MODE: &str = "XDP_ATTACH_MODE";
pub const EBPF_MEMLOCK_LIMIT: &str = "EBPF_MEMLOCK_LIMIT";

// Port configuration
pub const METRICS_PORT: &str = "METRICS_PORT";
pub const RPC_PORT: &str = "RPC_PORT";
pub const WS_PORT: &str = "WS_PORT";
pub const P2P_PORT: &str = "P2P_PORT";

// Data directory configuration
pub const DATA_DIR: &str = "DATA_DIR";

// Deprecated: Use METRICS_FALLBACK_PORTS and RPC_FALLBACK_PORTS instead
#[deprecated(since = "0.2.0", note = "Use METRICS_FALLBACK_PORTS and RPC_FALLBACK_PORTS")]
pub const METRICS_FALLBACK_PORT_SEQUENCE: &[u16] = &[9091, 9092, 8080, 3000];

// Deprecated: Use RPC_FALLBACK_PORTS instead
#[deprecated(since = "0.2.0", note = "Use RPC_FALLBACK_PORTS")]
pub const RPC_FALLBACK_PORT_SEQUENCE: &[u16] = &[9092, 8080, 3000, 8081];
