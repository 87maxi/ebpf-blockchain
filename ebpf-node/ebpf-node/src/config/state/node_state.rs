//! NodeState implementation module
//! Contains the NodeState struct and its methods

use std::{
    collections::HashSet,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc, Mutex, RwLock,
    },
};

use libp2p::{Multiaddr, PeerId};
use rocksdb::DB;
use tokio::sync::{broadcast, mpsc};

use crate::{
    config::{
        node::NodeConfig,
        types::{
            Block, BlockHash, BlockSignature, Checkpoint, SignatureType, SlashingEvent,
            Transaction, ValidatorId,
        },
    },
    crypto::{FHEConsensus, FheEngine},
    security::{
        eclipse::EclipseProtection, peer_store::PeerStore, replay::ReplayProtection,
        sybil::SybilProtection,
    },
};

/// Node state shared across the application
///
/// ⚠️ TODO: This is a transitional structure. In Phase 3, this will be replaced
/// by NodeContext with 6 specialized services (NodeIdentity, BlockStorage,
/// SecurityServices, ConsensusCoordinator, NodeMetrics, NodeConfig).
pub struct NodeState {
    pub start_time: std::time::Instant,
    pub db: Arc<DB>,
    pub peer_store: PeerStore,
    pub replay_protection: ReplayProtection,
    pub sybil_protection: SybilProtection,
    pub eclipse_protection: EclipseProtection,
    pub tx_rpc: mpsc::Sender<Transaction>,
    pub tx_ws: broadcast::Sender<String>,
    pub config: NodeConfig,
    /// Strongly-typed validator ID (Newtype for compile-time safety)
    pub local_peer_id: ValidatorId,
    /// Validator peers as strongly-typed IDs with HashSet for O(1) lookups
    pub validator_peers: Arc<RwLock<HashSet<ValidatorId>>>,
    pub blocks_proposed: AtomicU64,
    pub transactions_processed: AtomicU64,
    #[allow(dead_code)]
    pub hot_reload_manager: Arc<crate::ebpf::hot_reload::EbpfHotReloadManager>,
    /// Atomic proposer rotation index for lock-free access
    pub proposer_rotation_index: AtomicU64,
    /// Ed25519 signing key (no Option - must exist for node to function)
    pub signing_key: Arc<ed25519_dalek::SigningKey>,
    /// Ed25519 verifying key
    pub verifying_key: Arc<ed25519_dalek::VerifyingKey>,
    /// FHE consensus engine
    pub fhe_consensus: Arc<Mutex<crate::p2p::fhe_consensus::FHEConsensus>>,
}

impl NodeState {
    /// Create new NodeState
    pub fn new(
        db: Arc<DB>,
        peer_store: PeerStore,
        replay_protection: ReplayProtection,
        sybil_protection: SybilProtection,
        eclipse_protection: EclipseProtection,
        tx_rpc: mpsc::Sender<Transaction>,
        tx_ws: broadcast::Sender<String>,
        config: NodeConfig,
        local_peer_id: ValidatorId,
        signing_key: Arc<ed25519_dalek::SigningKey>,
        verifying_key: Arc<ed25519_dalek::VerifyingKey>,
        fhe_consensus: Arc<Mutex<FHEConsensus>>,
    ) -> Self {
        Self {
            start_time: std::time::Instant::now(),
            db,
            peer_store,
            replay_protection,
            sybil_protection,
            eclipse_protection,
            tx_rpc,
            tx_ws,
            config,
            local_peer_id,
            validator_peers: Arc::new(RwLock::new(HashSet::new())),
            blocks_proposed: AtomicU64::new(0),
            transactions_processed: AtomicU64::new(0),
            hot_reload_manager: Arc::new(crate::ebpf::hot_reload::EbpfHotReloadManager::new(
                config.iface.clone(),
            )),
            proposer_rotation_index: AtomicU64::new(0),
            signing_key,
            verifying_key,
            fhe_consensus,
        }
    }

    /// Get next proposer using round-robin rotation (lock-free for index)
    pub fn get_next_proposer(&self) -> Option<ValidatorId> {
        // Atomic increment - no lock needed for counter
        let idx = self.proposer_rotation_index.fetch_add(1, Ordering::Relaxed);

        let validators: Vec<ValidatorId> = self
            .validator_peers
            .read()
            .unwrap()
            .iter()
            .cloned()
            .collect();
        if validators.is_empty() {
            return None;
        }

        let proposer = validators[(idx as usize) % validators.len()];
        Some(proposer)
    }

    /// Register a validator peer with O(1) HashSet insert
    pub fn register_validator(&self, peer_id: ValidatorId) {
        self.validator_peers.write().unwrap().insert(peer_id);
        // HashSet::insert automatically handles duplicates - no contains check needed
    }

    /// Get validator peers count
    pub fn get_validator_count(&self) -> usize {
        self.validator_peers.read().unwrap().len()
    }

    /// Check if a validator is registered with O(1) HashSet contains
    pub fn is_validator(&self, peer_id: &ValidatorId) -> bool {
        self.validator_peers.read().unwrap().contains(peer_id)
    }

    /// Get all validators as Vec (useful for iteration)
    pub fn get_all_validators(&self) -> Vec<ValidatorId> {
        self.validator_peers
            .read()
            .unwrap()
            .iter()
            .cloned()
            .collect()
    }

    /// Get current proposer (without rotation)
    pub fn get_current_proposer(&self) -> Option<ValidatorId> {
        let idx = self.proposer_rotation_index.load(Ordering::Relaxed);
        let validators: Vec<ValidatorId> = self
            .validator_peers
            .read()
            .unwrap()
            .iter()
            .cloned()
            .collect();
        if validators.is_empty() {
            return None;
        }
        Some(validators[(idx as usize) % validators.len()])
    }

    /// Create a new block and persist to RocksDB (optimized with cache)
    pub fn create_block(&self, transactions: Vec<Transaction>) -> anyhow::Result<Block> {
        // Load latest height from cache or DB
        let latest_height: u64 = self
            .db
            .get(b"latest_height".as_ref())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize(&v).ok())
            .unwrap_or(0);

        let height = latest_height + 1;

        // Get parent hash from cache or DB
        let parent_hash = if latest_height > 0 {
            let parent_key = format!("block:{}", latest_height);
            self.db
                .get(parent_key.as_bytes())
                .ok()
                .flatten()
                .and_then(|v| {
                    bincode::deserialize::<Block>(&v)
                        .ok()
                        .map(|block| block.hash)
                })
                .unwrap_or_else(|| BlockHash::genesis())
        } else {
            BlockHash::genesis()
        };

        // Get proposer (atomic access to counter)
        let proposer = self.get_next_proposer().unwrap_or(self.local_peer_id);

        let timestamp = get_current_timestamp();
        let total_validators = self.get_validator_count();

        // Create block with strong types
        let block = Block::new(
            height,
            parent_hash,
            proposer,
            timestamp,
            total_validators,
            transactions,
        );

        // Persist block with WriteBatch for atomicity
        let mut batch = rocksdb::WriteBatch::default();
        let block_key = format!("block:{}", height);
        let block_data = bincode::serialize(&block)?;
        batch.put(block_key.as_bytes(), block_data);

        // Update latest_height
        let height_data = bincode::serialize(&height)?;
        batch.put(b"latest_height".as_ref(), height_data);

        self.db.write(batch)?;

        // Update metrics
        self.blocks_proposed.fetch_add(1, Ordering::Relaxed);
        self.transactions_processed
            .fetch_add(block.transactions.len() as u64, Ordering::Relaxed);

        Ok(block)
    }

    /// Record a slashing event (optimized with WriteBatch)
    pub fn record_slashing_event(&self, event: SlashingEvent) -> anyhow::Result<()> {
        // Use atomic counter key for O(1) access
        let count_key = format!("slashing_count:{}", event.validator_id);
        let events_key = format!("slashing_events:{}", event.validator_id);

        // Get current count from DB
        let current_count: u32 = self
            .db
            .get(count_key.as_bytes())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize(&v).ok())
            .unwrap_or(0);

        // Increment counter
        let new_count = current_count + 1;

        // Use WriteBatch for atomicity
        let mut batch = rocksdb::WriteBatch::default();
        batch.put(count_key.as_bytes(), bincode::serialize(&new_count)?);

        // Store individual event with index
        let event_key = format!("{}:{}", events_key, new_count);
        batch.put(event_key.as_bytes(), bincode::serialize(&event)?);

        self.db.write(batch)?;
        crate::metrics::prometheus::SLASHING_EVENTS.inc();
        Ok(())
    }

    /// Create a checkpoint at checkpoint intervals with strong types
    pub fn create_checkpoint(&self, block: &Block) -> anyhow::Result<Checkpoint> {
        let checkpoint = Checkpoint {
            height: block.height,
            state_root: block.hash.clone(),
            timestamp: block.timestamp,
            validators: self.validator_peers.read().unwrap().clone(),
            signature: Vec::new(),
        };

        // Persist checkpoint
        let key = format!("checkpoint:{}", checkpoint.height);
        self.db
            .put(key.as_bytes(), bincode::serialize(&checkpoint)?)?;

        Ok(checkpoint)
    }

    /// Get the latest checkpoint
    pub fn get_latest_checkpoint(&self) -> Option<Checkpoint> {
        let latest_height: u64 = self
            .db
            .get(b"latest_height".as_ref())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize(&v).ok())
            .unwrap_or(0);

        let checkpoint_height = (latest_height / crate::config::types::CHECKPOINT_INTERVAL)
            * crate::config::types::CHECKPOINT_INTERVAL;
        if checkpoint_height > 0 {
            let key = format!("checkpoint:{}", checkpoint_height);
            self.db
                .get(key.as_bytes())
                .ok()
                .flatten()
                .and_then(|v| bincode::deserialize(&v).ok())
        } else {
            None
        }
    }

    /// Check if a validator is slashed (2+ offenses) - O(1) with counter (strong types)
    pub fn is_slashed(&self, validator_id: &ValidatorId) -> bool {
        let key = format!("slashing_count:{}", validator_id.to_base58());
        self.db
            .get(key.as_bytes())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize::<u32>(&v).ok())
            .map(|count| count >= 2)
            .unwrap_or(false)
    }
}
