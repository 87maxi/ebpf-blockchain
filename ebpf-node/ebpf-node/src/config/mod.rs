// ============================================================================
// Config Module
// ============================================================================
// Central configuration and types for the eBPF Blockchain node

pub mod cli;
pub mod node;
pub mod types;

// Re-export main types for easy access
pub use node::*;
pub use types::*;

// Re-export port constants for use in other modules
pub use node::{DEFAULT_METRICS_PORT, DEFAULT_RPC_PORT, DEFAULT_WS_PORT, DEFAULT_P2P_PORT, METRICS_FALLBACK_PORTS, RPC_FALLBACK_PORTS, get_port_from_env};
