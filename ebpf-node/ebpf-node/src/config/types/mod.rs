//! Config types module
//! Re-exports all configuration-related types from submodules

pub mod block;
pub mod checkpoint;
pub mod identifiers;
pub mod responses;
pub mod transaction;
pub mod vote;

// Re-export main types explicitly to avoid ambiguity
pub use block::{Block, BlockHeader, BlockSignature, SignatureType};
pub use checkpoint::{Checkpoint, SlashingEvent, CHECKPOINT_INTERVAL};
// Re-export strong type identifiers
pub use identifiers::{BlockHash, TxId, ValidatorId, VoteId, NONCE_KEY_PREFIX, NONCE_MAX_AGE_SECS};
pub use responses::{
    BlockListResponse, BlockSummary, ErrorResponse, HealthResponse, NodeInfoResponse, PeerDetail,
    PeerListResponse, SecurityActionResponse, SecurityListResponse, SyncRequest, SyncResponse,
    TransactionCreateResponse, TransactionGetResponse,
};
pub use transaction::{NetworkMessage, Transaction, TxStatus, PROCESSED_TX_PREFIX};
pub use vote::{SignedVote, Vote};
