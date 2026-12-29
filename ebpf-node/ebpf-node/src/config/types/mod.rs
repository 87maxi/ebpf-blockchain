//! Config types module
//! Re-exports all configuration-related types from submodules

pub mod transaction;
pub mod vote;
pub mod block;
pub mod checkpoint;
pub mod responses;
pub mod identifiers;

// Re-export main types explicitly to avoid ambiguity
pub use transaction::{Transaction, TxStatus};
pub use vote::{Vote, SignedVote};
pub use block::{Block, BlockHeader};
pub use checkpoint::Checkpoint;
pub use responses::{
    NodeInfoResponse, PeerListResponse, PeerDetail, TransactionCreateResponse,
    TransactionGetResponse, BlockListResponse, BlockSummary, SyncRequest, SyncResponse,
    SecurityListResponse, SecurityActionResponse, HealthResponse, ErrorResponse
};

// Re-export strong type identifiers
pub use identifiers::{ValidatorId, BlockHash, TxId, VoteId};
