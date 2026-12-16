//! Key Management for FHE
//!
//! Manages key generation, rotation, and storage for FHE operations

use crate::crypto::fhe::{FheEngine, FheParameters};

/// FHE Key Manager
pub struct KeyManager {
    /// Current engine
    engine: FheEngine,
    /// Key rotation interval (in operations)
    rotation_interval: u64,
    /// Operation count
    operation_count: u64,
}

impl KeyManager {
    /// Create new KeyManager
    pub fn new() -> Self {
        Self {
            engine: FheEngine::new(),
            rotation_interval: 1000,
            operation_count: 0,
        }
    }
    
    /// Create with custom parameters
    pub fn with_params(params: FheParameters) -> Self {
        Self {
            engine: FheEngine::with_params(params),
            rotation_interval: 1000,
            operation_count: 0,
        }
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
}

impl Default for KeyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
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
}
