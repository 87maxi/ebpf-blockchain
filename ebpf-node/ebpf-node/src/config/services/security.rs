//! SecurityServices Module
//!
//! Provides security-related services:
//! - PeerStore: Persist and manage peer addresses
//! - ReplayProtection: Prevent replay attacks with nonce tracking
//! - SybilProtection: Limit connections per IP
//! - EclipseProtection: Detect and prevent eclipse attacks

pub mod eclipse;
pub mod peer_store;
pub mod replay;
pub mod sybil;

pub use eclipse::EclipseProtection;
pub use peer_store::PeerStore;
pub use replay::ReplayProtection;
pub use sybil::SybilProtection;

/// Aggregated security services
#[derive(Debug, Clone)]
pub struct SecurityServices {
    pub peer_store: PeerStore,
    pub replay_protection: ReplayProtection,
    pub sybil_protection: SybilProtection,
    pub eclipse_protection: EclipseProtection,
}

impl SecurityServices {
    /// Create new SecurityServices
    pub fn new(
        peer_store: PeerStore,
        replay_protection: ReplayProtection,
        sybil_protection: SybilProtection,
        eclipse_protection: EclipseProtection,
    ) -> Self {
        Self {
            peer_store,
            replay_protection,
            sybil_protection,
            eclipse_protection,
        }
    }
}
