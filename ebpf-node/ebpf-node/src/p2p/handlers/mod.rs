//! P2P handlers module
//! Extracted from event_loop.rs for better modularity and testability

pub mod encrypted_handler;
pub mod malicious_handler;
pub mod tx_handler;
pub mod vote_handler;

// Re-export main handler functions
pub use encrypted_handler::handle_encrypted_message;
pub use malicious_handler::handle_malicious_message;
pub use tx_handler::{handle_gossip_message_inner, handle_signed_vote, handle_tx_proposal};
pub use vote_handler::handle_vote;
