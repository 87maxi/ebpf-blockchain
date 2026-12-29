//! NodeContext - Orchestrator for specialized services
//!
//! This module replaces the monolithic NodeState with a composition of
//! specialized services following the Single Responsibility Principle.
//!
//! Services:
//! - Identity: Cryptographic identity and keys
//! - Storage: Block persistence and retrieval
//! - Security: Peer management and protection services
//! - Consensus: Validator set and proposer rotation
//! - Metrics: Node observability

use std::sync::Arc;

use rocksdb::DB;
use tokio::sync::{broadcast, mpsc};

use crate::config::node::NodeConfig;
use crate::config::services::{NodeIdentity, BlockStorage, SecurityServices, ConsensusCoordinator, NodeMetrics};
use crate::config::types::ValidatorId;
use crate::p2p::fhe_consensus::FHEConsensus;

/// NodeContext - Orchestrator for specialized services
///
/// Replaces the God Object NodeState with a composition of focused services.
/// Each service has a single responsibility and can be tested independently.
#[derive(Debug)]
pub struct NodeContext {
    /// Node configuration
    pub config: NodeConfig,
    
    /// Node identity and keys
    pub identity: Arc<NodeIdentity>,
    
    /// Block storage service
    pub storage: Arc<BlockStorage>,
    
    /// Security services
    pub security: Arc<SecurityServices>,
    
    /// Consensus coordination
    pub consensus: Arc<ConsensusCoordinator>,
    
    /// Node metrics
    pub metrics: Arc<NodeMetrics>,
    
    /// RPC channel for transactions
    pub tx_rpc: mpsc::Sender<crate::config::types::Transaction>,
    
    /// WebSocket channel for notifications
    pub tx_ws: broadcast::Sender<String>,
}

impl NodeContext {
    /// Create new NodeContext from existing NodeState components
    ///
    /// This is a transitional constructor. In production, NodeContext
    /// should be built directly without going through NodeState.
    pub fn from_components(
        config: NodeConfig,
        identity: Arc<NodeIdentity>,
        storage: Arc<BlockStorage>,
        security: Arc<SecurityServices>,
        consensus: Arc<ConsensusCoordinator>,
        metrics: Arc<NodeMetrics>,
        tx_rpc: mpsc::Sender<crate::config::types::Transaction>,
        tx_ws: broadcast::Sender<String>,
    ) -> Self {
        Self {
            config,
            identity,
            storage,
            security,
            consensus,
            metrics,
            tx_rpc,
            tx_ws,
        }
    }

    /// Create new NodeContext with fresh components
    ///
    /// # Arguments
    /// * `db` - RocksDB database handle
    /// * `config` - Node configuration
    /// * `keypair` - libp2p keypair for identity
    /// * `tx_rpc` - Transaction RPC sender
    /// * `tx_ws` - WebSocket notification sender
    pub fn new(
        db: Arc<DB>,
        config: NodeConfig,
        keypair: libp2p::identity::Keypair,
        tx_rpc: mpsc::Sender<crate::config::types::Transaction>,
        tx_ws: broadcast::Sender<String>,
    ) -> Self {
        // Create identity service
        let identity = Arc::new(NodeIdentity::from_keypair(&keypair));

        // Create storage service
        let storage = Arc::new(BlockStorage::new(db.clone()));

        // Create security services
        let security = Arc::new(SecurityServices::new(
            crate::security::peer_store::PeerStore::new(db.clone()),
            crate::security::replay::ReplayProtection::new(db.clone()),
            crate::security::sybil::SybilProtection::new(db.clone(), 3),
            crate::security::eclipse::EclipseProtection::new(db.clone()),
        ));

        // Create consensus service
        let fhe_consensus = FHEConsensus::new(
            crate::crypto::FheEngine::new(),
            libp2p::gossipsub::IdentTopic::new("fhe-consensus"),
        );
        let consensus = Arc::new(ConsensusCoordinator::new(fhe_consensus));

        // Create metrics service
        let metrics = Arc::new(NodeMetrics::new());

        Self::from_components(
            config,
            identity,
            storage,
            security,
            consensus,
            metrics,
            tx_rpc,
            tx_ws,
        )
    }

    /// Create genesis block
    pub fn create_genesis_block(&self) -> anyhow::Result<crate::config::types::Block> {
        let timestamp = crate::config::node::get_current_timestamp();
        
        let block = self.storage.create_block(
            0,
            crate::config::types::BlockHash::genesis(),
            self.identity.peer_id,
            timestamp,
            0,
            vec![],
        )?;

        // Register local peer as first validator
        self.consensus.register_validator(self.identity.peer_id);

        Ok(block)
    }

    /// Create a new block with transactions
    pub fn create_block(
        &self,
        transactions: Vec<crate::config::types::Transaction>,
    ) -> anyhow::Result<crate::config::types::Block> {
        let height = self.storage.get_latest_height() + 1;
        let parent_hash = self.storage.get_parent_hash(height);
        let proposer = self
            .consensus
            .get_next_proposer()
            .unwrap_or(self.identity.peer_id);
        let timestamp = crate::config::node::get_current_timestamp();
        let total_validators = self.consensus.get_validator_count();

        let block = self.storage.create_block(
            height,
            parent_hash,
            proposer,
            timestamp,
            total_validators,
            transactions,
        )?;

        // Update metrics
        self.metrics.record_block_proposed();
        self.metrics.record_transactions(transactions.len());

        Ok(block)
    }

    /// Get current height
    pub fn current_height(&self) -> u64 {
        self.storage.get_latest_height()
    }

    /// Check if validator is slashed
    pub fn is_slashed(&self, validator_id: &ValidatorId) -> bool {
        let key = format!("slashing_count:{}", validator_id.to_base58());
        self.storage.db
            .get(key.as_bytes())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize::<u32>(&v).ok())
            .map(|count| count >= 2)
            .unwrap_or(false)
    }

    /// Record slashing event
    pub fn record_slashing_event(&self, event: crate::config::types::SlashingEvent) -> anyhow::Result<()> {
        let key = format!("slashing_count:{}", event.validator_id.to_base58());
        let events_key = format!("slashing_events:{}", event.validator_id.to_base58());

        let current_count: u32 = self.storage.db
            .get(key.as_bytes())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize(&v).ok())
            .unwrap_or(0);

        let new_count = current_count + 1;

        use rocksdb::WriteBatch;
        let mut batch = WriteBatch::default();
        batch.put(key.as_bytes(), bincode::serialize(&new_count)?);
        
        let event_key = format!("{}:{}", events_key, new_count);
        batch.put(event_key.as_bytes(), bincode::serialize(&event)?);

        self.storage.db.write(batch)?;
        
        self.metrics.record_slashing_event();
        crate::metrics::prometheus::SLASHING_EVENTS.inc();
        
        Ok(())
    }
}
