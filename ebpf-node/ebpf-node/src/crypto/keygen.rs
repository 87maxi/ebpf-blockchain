//! Key Management for FHE
//!
//! Manages key generation, rotation, and storage for FHE operations
//! Supports persistent storage in RocksDB for key survival across restarts

use crate::config::constants::KEY_ROTATION_INTERVAL;
use crate::crypto::fhe::{FheEngine, FheParameters};
use bincode;
use rocksdb::DB;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tracing;

/// Persistent key storage structure
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct EncryptedKeyStorage {
    /// Secret key bytes (32 bytes for ChaCha20)
    pub secret_key: Vec<u8>,
    /// Public key bytes (for simulation)
    pub public_key: Vec<u8>,
    /// Key creation timestamp
    pub created_at: u64,
    /// Key version for rotation tracking
    pub version: u64,
}

impl EncryptedKeyStorage {
    /// Create new key storage
    pub fn new(secret_key: Vec<u8>, public_key: Vec<u8>) -> Self {
        Self {
            secret_key,
            public_key,
            created_at: Self::current_timestamp(),
            version: 1,
        }
    }

    /// Get current Unix timestamp
    fn current_timestamp() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
    }
}

/// Database key for FHE keys
const FHE_KEYS_DB_KEY: &str = "fhe_keys";

/// FHE Key Manager with persistent storage
pub struct KeyManager {
    /// Current engine
    engine: FheEngine,
    /// Database for persistence (optional)
    db: Option<Arc<DB>>,
    /// Key rotation interval (in operations)
    rotation_interval: u64,
    /// Operation count
    operation_count: u64,
}

impl KeyManager {
    /// Create new KeyManager without persistence
    pub fn new() -> Self {
        Self {
            engine: FheEngine::new(),
            db: None,
            rotation_interval: KEY_ROTATION_INTERVAL,
            operation_count: 0,
        }
    }

    /// Create KeyManager with persistent storage
    pub fn with_db(db: Arc<DB>) -> Self {
        let mut km = Self {
            engine: FheEngine::new(),
            db: Some(db),
            rotation_interval: KEY_ROTATION_INTERVAL,
            operation_count: 0,
        };

        // Load existing keys if available
        km.load_keys();

        km
    }

    /// Create with custom parameters
    pub fn with_params(params: FheParameters) -> Self {
        Self {
            engine: FheEngine::with_params(params),
            db: None,
            rotation_interval: KEY_ROTATION_INTERVAL,
            operation_count: 0,
        }
    }

    /// Create with custom parameters and database
    pub fn with_params_and_db(params: FheParameters, db: Arc<DB>) -> Self {
        let mut km = Self {
            engine: FheEngine::with_params(params),
            db: Some(db),
            rotation_interval: KEY_ROTATION_INTERVAL,
            operation_count: 0,
        };

        km.load_keys();
        km
    }

    /// Get reference to engine
    pub fn engine(&self) -> &FheEngine {
        &self.engine
    }

    /// Get mutable reference to engine
    pub fn engine_mut(&mut self) -> &mut FheEngine {
        &mut self.engine
    }

    /// Increment operation count
    pub fn inc_operations(&mut self) {
        self.operation_count += 1;
    }

    /// Check if key rotation is needed
    pub fn needs_rotation(&self) -> bool {
        self.operation_count >= self.rotation_interval
    }

    /// Rotate keys
    pub fn rotate_keys(&mut self) {
        self.engine.rotate_keys();
        self.operation_count = 0;
    }

    /// Set rotation interval
    pub fn set_rotation_interval(&mut self, interval: u64) {
        self.rotation_interval = interval;
    }

    /// Get operation count
    pub fn operation_count(&self) -> u64 {
        self.operation_count
    }

    /// Get parameters
    pub fn parameters(&self) -> &FheParameters {
        self.engine.parameters()
    }

    /// Save keys to persistent storage
    pub fn save_keys(&self) -> Result<(), String> {
        if let Some(ref db) = self.db {
            let secret_key = self.engine.secret_key_bytes.clone();
            let public_key = self.engine.public_key_bytes.clone();

            let storage = EncryptedKeyStorage::new(secret_key, public_key);

            let serialized =
                bincode::serialize(&storage).map_err(|e| format!("Serialization error: {}", e))?;

            db.put(FHE_KEYS_DB_KEY.as_bytes(), serialized)
                .map_err(|e| format!("Database error: {}", e))?;

            Ok(())
        } else {
            Err("No database configured for persistence".to_string())
        }
    }

    /// Load keys from persistent storage
    pub fn load_keys(&mut self) {
        if let Some(ref db) = self.db {
            if let Ok(Some(data)) = db.get(FHE_KEYS_DB_KEY.as_bytes()) {
                match bincode::deserialize::<EncryptedKeyStorage>(&data) {
                    Ok(storage) => {
                        // Restore keys from storage
                        self.engine.secret_key_bytes = storage.secret_key;
                        self.engine.public_key_bytes = storage.public_key;
                        tracing::info!("Loaded FHE keys from persistent storage");
                    }
                    Err(e) => {
                        tracing::warn!("Failed to deserialize keys from storage: {}", e);
                        tracing::info!("Generating new keys");
                        self.engine.rotate_keys();
                    }
                }
            } else {
                tracing::info!("No existing keys found, generating new keys");
                self.engine.rotate_keys();
            }
        } else {
            tracing::info!("No database configured, generating ephemeral keys");
            self.engine.rotate_keys();
        }
    }

    /// Force save keys to persistent storage
    pub fn force_save_keys(&mut self) -> Result<(), String> {
        self.save_keys()
    }
}

impl Default for KeyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rocksdb::DB;
    use tempfile::TempDir;

    #[test]
    fn test_key_manager_creation() {
        let km = KeyManager::new();
        assert_eq!(km.operation_count(), 0);
        assert!(km.parameters().degree == 1024);
    }

    #[test]
    fn test_operations_counting() {
        let mut km = KeyManager::new();
        km.inc_operations();
        assert_eq!(km.operation_count(), 1);
    }

    #[test]
    fn test_key_rotation() {
        let mut km = KeyManager::new();
        km.set_rotation_interval(2);
        km.inc_operations();
        km.inc_operations();

        assert!(km.needs_rotation());
        km.rotate_keys();
        assert_eq!(km.operation_count(), 0);
    }

    #[test]
    fn test_key_persistence() {
        // Create temporary database
        let temp_dir = TempDir::new().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();
        let db = Arc::new(DB::open_default(db_path).unwrap());

        // Create KeyManager with persistence
        let mut km = KeyManager::with_db(db.clone());

        // Save keys
        let result = km.save_keys();
        assert!(result.is_ok(), "Key save should succeed");

        // Create new KeyManager and load keys
        let km2 = KeyManager::with_db(db.clone());
        assert!(
            km2.engine.secret_key_bytes == km.engine.secret_key_bytes,
            "Keys should be restored"
        );
    }

    #[test]
    fn test_key_rotation_with_persistence() {
        let temp_dir = TempDir::new().unwrap();
        let db_path = temp_dir.path().to_str().unwrap();
        let db = Arc::new(DB::open_default(db_path).unwrap());

        let mut km = KeyManager::with_db(db.clone());

        // Initial keys
        let initial_secret = km.engine.secret_key_bytes.clone();

        // Rotate and save
        km.rotate_keys();
        km.save_keys().unwrap();

        // Load and verify keys changed
        let km2 = KeyManager::with_db(db.clone());
        assert_ne!(
            km2.engine.secret_key_bytes, initial_secret,
            "Keys should be different after rotation"
        );
    }
}
