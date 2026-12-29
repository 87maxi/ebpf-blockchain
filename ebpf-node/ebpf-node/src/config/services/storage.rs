//! BlockStorage Service
//!
//! Manages block persistence, retrieval, and cache using RocksDB.
//! Provides optimized I/O with WriteBatch and in-memory caching.

use std::sync::Arc;

use rocksdb::{WriteBatch, DB};
use tracing::{info, warn};

use crate::config::types::{Block, BlockHash, ValidatorId};

/// BlockStorage Service
///
/// Handles block persistence and retrieval with:
/// - Atomic writes using WriteBatch
/// - In-memory cache for hot data (latest_height, last_block_hash)
/// - Optimized I/O with batched operations
#[derive(Debug)]
pub struct BlockStorage {
    /// RocksDB database handle
    pub db: Arc<DB>,
    /// Latest block height (cached in memory)
    pub latest_height: std::sync::atomic::AtomicU64,
    /// Last block hash (cached for quick parent lookup)
    pub last_block_hash: std::sync::RwLock<Option<BlockHash>>,
}

impl BlockStorage {
    /// Create new BlockStorage
    pub fn new(db: Arc<DB>) -> Self {
        // Load latest height from DB for cache initialization
        let latest_height = db
            .get(b"latest_height".as_ref())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize(&v).ok())
            .unwrap_or(0);

        // Load last block hash for cache initialization
        let last_block_hash = if latest_height > 0 {
            let key = format!("block:{}", latest_height);
            db.get(key.as_bytes())
                .ok()
                .flatten()
                .and_then(|v| bincode::deserialize::<Block>(&v).ok())
                .map(|b| b.hash)
        } else {
            None
        };

        Self {
            db,
            latest_height: std::sync::atomic::AtomicU64::new(latest_height),
            last_block_hash: std::sync::RwLock::new(last_block_hash),
        }
    }

    /// Get the latest block height
    pub fn get_latest_height(&self) -> u64 {
        self.latest_height.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Get parent hash for block at given height
    pub fn get_parent_hash(&self, height: u64) -> BlockHash {
        if height == 0 {
            return BlockHash::genesis();
        }

        let parent_height = height - 1;

        // First check cache
        {
            if let Some(ref last_hash) = *self.last_block_hash.read().unwrap() {
                let cached_height = self.get_latest_height();
                if parent_height == cached_height {
                    return *last_hash;
                }
            }
        }

        // Fall back to DB
        let key = format!("block:{}", parent_height);
        self.db
            .get(key.as_bytes())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize::<Block>(&v).ok())
            .map(|b| b.hash)
            .unwrap_or(BlockHash::genesis())
    }

    /// Create and persist a new block with optimized I/O
    pub fn create_block(
        &self,
        height: u64,
        parent_hash: BlockHash,
        proposer: ValidatorId,
        timestamp: u64,
        total_validators: usize,
        transactions: Vec<crate::config::types::Transaction>,
    ) -> anyhow::Result<Block> {
        // Use WriteBatch for atomic write
        let mut batch = WriteBatch::default();

        let block = Block::new(
            height,
            parent_hash,
            proposer,
            timestamp,
            total_validators,
            transactions,
        );

        // Serialize block
        let block_key = format!("block:{}", height);
        let block_data = bincode::serialize(&block)?;
        batch.put(block_key.as_bytes(), block_data);

        // Update latest_height
        let height_data = bincode::serialize(&height)?;
        batch.put(b"latest_height".as_bytes(), height_data);

        // Write atomically
        self.db.write(batch)?;

        // Update cache
        self.latest_height
            .store(height, std::sync::atomic::Ordering::SeqCst);
        *self.last_block_hash.write().unwrap() = Some(block.hash);

        info!(
            event = "block_created",
            height = height,
            hash = %block.hash.to_hex(),
            proposer = %proposer.to_base58(),
            "Block persisted successfully"
        );

        Ok(block)
    }

    /// Get a block by height
    pub fn get_block(&self, height: u64) -> Option<Block> {
        let key = format!("block:{}", height);
        self.db
            .get(key.as_bytes())
            .ok()
            .flatten()
            .and_then(|v| bincode::deserialize::<Block>(&v).ok())
    }

    /// Get genesis block
    pub fn get_genesis_block(&self) -> Option<Block> {
        self.get_block(0)
    }

    /// Verify block hash matches expected
    pub fn verify_block_hash(&self, height: u64, expected_hash: BlockHash) -> bool {
        self.get_block(height)
            .map(|b| b.hash == expected_hash)
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use tempfile::TempDir;

    use super::*;

    fn create_test_storage() -> BlockStorage {
        let temp_dir = TempDir::new().unwrap();
        let opts = rocksdb::Options::default();
        opts.create_if_missing(true);
        let db = Arc::new(DB::open(&opts, temp_dir.path()).unwrap());
        BlockStorage::new(db)
    }

    #[test]
    fn test_block_storage_creation() {
        let storage = create_test_storage();
        assert_eq!(storage.get_latest_height(), 0);
    }

    #[test]
    fn test_create_block() {
        let storage = create_test_storage();

        let tx =
            crate::config::types::Transaction::new("tx_001".to_string(), "data".to_string(), 1);

        let block = storage
            .create_block(
                1,
                BlockHash::genesis(),
                ValidatorId::from_peer_id(libp2p::PeerId::random()),
                1000000,
                3,
                vec![tx],
            )
            .unwrap();

        assert_eq!(block.height, 1);
        assert!(block.hash.to_hex().starts_with("0x"));
        assert_eq!(storage.get_latest_height(), 1);
    }

    #[test]
    fn test_get_block() {
        let storage = create_test_storage();

        // Create block
        let tx =
            crate::config::types::Transaction::new("tx_001".to_string(), "data".to_string(), 1);
        let block = storage
            .create_block(
                1,
                BlockHash::genesis(),
                ValidatorId::from_peer_id(libp2p::PeerId::random()),
                1000000,
                3,
                vec![tx],
            )
            .unwrap();

        // Retrieve block
        let retrieved = storage.get_block(1).unwrap();
        assert_eq!(retrieved.height, block.height);
        assert_eq!(retrieved.hash, block.hash);
    }
}
