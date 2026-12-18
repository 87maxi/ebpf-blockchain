//! NodeState implementation module
//! Contains the NodeState struct and its methods

use std::sync::{Arc, Mutex};

use libp2p::{Multiaddr, PeerId};
use rocksdb::DB;
use tokio::sync::{broadcast, mpsc};

use crate::config::types::{Block, Checkpoint, SlashingEvent};
use crate::crypto::{FHEConsensus, FheEngine};
use crate::security::{
    eclipse::EclipseProtection, peer_store::PeerStore, replay::ReplayProtection,
    sybil::SybilProtection,
};

/// Node state shared across the application
pub struct NodeState {
    pub start_time: std::time::Instant,
    pub db: Arc<DB>,
    pub peer_store: PeerStore,
    pub replay_protection: ReplayProtection,
    pub sybil_protection: SybilProtection,
    pub eclipse_protection: EclipseProtection,
    pub tx_rpc: mpsc::Sender<crate::config::types::Transaction>,
    pub tx_ws: broadcast::Sender<String>,
    pub config: crate::config::node::NodeConfig,
    pub local_peer_id: String,
    pub public_key: String,
    pub blocks_proposed: u64,
    pub transactions_processed: u64,
    #[allow(dead_code)]
    pub hot_reload_manager: Arc<crate::ebpf::hot_reload::EbpfHotReloadManager>,
    pub proposer_rotation_index: Arc<Mutex<u64>>,
    pub validator_peers: Arc<Mutex<Vec<String>>>,
    pub signing_key: Arc<Mutex<Option<ed25519_dalek::SigningKey>>>,
    pub verifying_key: Arc<ed25519_dalek::VerifyingKey>,
    pub fhe_consensus: Arc<Mutex<crate::p2p::fhe_consensus::FHEConsensus>>,
}

impl NodeState {
    /// Get next proposer using round-robin rotation
    pub fn get_next_proposer(&self) -> Option<String> {
        let mut idx = self.proposer_rotation_index.lock().unwrap();
        let validators = self.validator_peers.lock().unwrap();
        if validators.is_empty() {
            return None;
        }
        let proposer = validators[*idx as usize % validators.len()].clone();
        *idx += 1;
        Some(proposer)
    }

    /// Register a validator peer
    pub fn register_validator(&self, peer_id: String) {
        let mut validators = self.validator_peers.lock().unwrap();
        if !validators.contains(&peer_id) {
            validators.push(peer_id);
        }
    }

    /// Create a new block and persist to RocksDB
    pub fn create_block(&self, transactions: Vec<String>) -> anyhow::Result<Block> {
        let latest_height: u64 = self
            .db
            .get(b"latest_height".as_ref())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize(&v).ok())
            .unwrap_or(0);

        let height = latest_height + 1;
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
                .unwrap_or_else(|| "genesis".to_string())
        } else {
            "genesis".to_string()
        };

        let proposer = self
            .get_next_proposer()
            .unwrap_or_else(|| self.local_peer_id.clone());
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        // Compute real hash using SHA256
        let mut hasher = sha2::Sha256::new();
        hasher.update(height.to_string().as_bytes());
        hasher.update(parent_hash.as_bytes());
        hasher.update(proposer.as_bytes());
        hasher.update(timestamp.to_string().as_bytes());
        for tx in &transactions {
            hasher.update(tx.as_bytes());
        }
        let hash = format!("0x{:x}", hasher.finalize());

        let block = Block {
            height,
            hash,
            parent_hash,
            proposer,
            timestamp,
            transactions,
            quorum_votes: 0,
            total_validators: 0,
        };

        // Persist block
        let block_key = format!("block:{}", height);
        let block_data = bincode::serialize(&block)?;
        self.db.put(block_key.as_bytes(), block_data)?;

        // Update latest_height
        self.db
            .put(b"latest_height".as_ref(), bincode::serialize(&height)?)?;

        Ok(block)
    }

    /// Record a slashing event
    pub fn record_slashing_event(&self, event: SlashingEvent) -> anyhow::Result<()> {
        let key = format!("slashing:{}", event.validator_id);
        let mut events: Vec<SlashingEvent> = self
            .db
            .get(key.as_bytes())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize(&v).ok())
            .unwrap_or_default();

        events.push(event);
        self.db.put(key.as_bytes(), bincode::serialize(&events)?)?;
        crate::metrics::prometheus::SLASHING_EVENTS.inc();
        Ok(())
    }

    /// Check if a validator is slashed (2+ offenses)
    pub fn is_slashed(&self, validator_id: &str) -> bool {
        let key = format!("slashing:{}", validator_id);
        self.db
            .get(key.as_bytes())
            .ok()
            .flatten()
            .map(|v| {
                let events: Vec<SlashingEvent> = bincode::deserialize(&v).unwrap_or_default();
                events.len() >= 2
            })
            .unwrap_or(false)
    }

    /// Create a checkpoint at checkpoint intervals
    pub fn create_checkpoint(&self, block: &Block) -> anyhow::Result<Checkpoint> {
        let checkpoint = Checkpoint {
            height: block.height,
            state_root: block.hash.clone(),
            timestamp: block.timestamp,
            validators: self.validator_peers.lock().unwrap().clone(),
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
}
