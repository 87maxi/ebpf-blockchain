//! Config types module
//! Re-exports all configuration-related types from submodules

pub mod block;
pub mod checkpoint;
pub mod identifiers;
pub mod responses;
pub mod transaction;
pub mod vote;

// Re-export main types explicitly to avoid ambiguity
pub use block::{Block, BlockHeader};
pub use checkpoint::Checkpoint;
// Re-export strong type identifiers
pub use identifiers::{BlockHash, TxId, ValidatorId, VoteId};
pub use responses::{
    BlockListResponse, BlockSummary, ErrorResponse, HealthResponse, NodeInfoResponse, PeerDetail,
    PeerListResponse, SecurityActionResponse, SecurityListResponse, SyncRequest, SyncResponse,
    TransactionCreateResponse, TransactionGetResponse,
};
pub use transaction::{Transaction, TxStatus};
pub use vote::{SignedVote, Vote};
