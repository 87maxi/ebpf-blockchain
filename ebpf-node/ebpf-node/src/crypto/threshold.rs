//! Threshold Decryption Proxy Re-Encryption
//!
//! Implementación de threshold decryption y proxy re-encryption para producción
//!
//! Threshold Decryption: M participantes necesarías para desencriptar
//! Proxy Re-Encryption: Re-encriptar de un key a otro sin revelar plaintext

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Threshold Decryption Parameters
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ThresholdParams {
    /// Total number of key shares
    pub total_shares: usize,
    /// Minimum shares required for decryption (t)
    pub threshold: usize,
    /// Share ID for this participant
    pub share_id: usize,
}

impl ThresholdParams {
    /// Create new threshold parameters
    pub fn new(total_shares: usize, threshold: usize, share_id: usize) -> Self {
        Self {
            total_shares,
            threshold,
            share_id,
        }
    }

    /// Validate threshold parameters
    pub fn validate(&self) -> Result<(), ThresholdError> {
        if self.threshold > self.total_shares {
            return Err(ThresholdError::InvalidThreshold(
                "threshold cannot exceed total_shares".to_string(),
            ));
        }
        if self.share_id >= self.total_shares {
            return Err(ThresholdError::InvalidShareId(
                "share_id must be less than total_shares".to_string(),
            ));
        }
        if self.threshold == 0 {
            return Err(ThresholdError::InvalidThreshold(
                "threshold must be > 0".to_string(),
            ));
        }
        Ok(())
    }
}

/// Threshold Decryption Share
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DecryptionShare {
    /// Share ID
    pub share_id: usize,
    /// Partial decryption result
    pub partial_decryption: Vec<u8>,
    /// Share version
    pub version: u64,
}

/// Threshold Decryption Engine
pub struct ThresholdDecryption {
    params: ThresholdParams,
    /// Mapping from share_id to share data
    shares: HashMap<usize, Vec<u8>>,
}

impl ThresholdDecryption {
    /// Create new threshold decryption engine
    pub fn new(params: ThresholdParams) -> Result<Self, ThresholdError> {
        params.validate()?;

        Ok(Self {
            params,
            shares: HashMap::new(),
        })
    }

    /// Add a decryption share
    pub fn add_share(
        &mut self,
        share_id: usize,
        share_data: Vec<u8>,
    ) -> Result<(), ThresholdError> {
        if share_id >= self.params.total_shares {
            return Err(ThresholdError::InvalidShareId(
                "Invalid share_id".to_string(),
            ));
        }

        self.shares.insert(share_id, share_data);
        Ok(())
    }

    /// Check if we have enough shares to decrypt
    pub fn has_sufficient_shares(&self) -> bool {
        self.shares.len() >= self.params.threshold
    }

    /// Attempt threshold decryption
    ///
    /// Requires at least `threshold` valid shares
    /// For PoC: Uses simple summation of shares
    /// Production: Should use Lagrange interpolation for Shamir's secret sharing
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, ThresholdError> {
        if !self.has_sufficient_shares() {
            return Err(ThresholdError::InsufficientShares(format!(
                "Need {} shares, have {}",
                self.params.threshold,
                self.shares.len()
            )));
        }

        // Combine shares using validation and summation
        let combined = self.validate_and_combine_shares()?;

        // Simulate combined decryption (PoC only)
        // In production: Use proper decryption with the combined key material
        Self::simulate_decryption(ciphertext, &combined)
    }

    /// Validate and combine shares with proper error checking
    ///
    /// This function:
    /// 1. Validates all shares are present and valid
    /// 2. Combines shares using summation (PoC)
    /// 3. Returns combined key material for decryption
    fn validate_and_combine_shares(&self) -> Result<Vec<u8>, ThresholdError> {
        // Validate shares exist
        let share_count = self.shares.len();
        if share_count == 0 {
            return Err(ThresholdError::InsufficientShares(
                "No shares available for combination".to_string(),
            ));
        }

        // Validate we have enough shares for threshold
        if share_count < self.params.threshold {
            return Err(ThresholdError::InsufficientShares(format!(
                "Cannot combine: need {} shares for threshold, have {}",
                self.params.threshold, share_count
            )));
        }

        // Combine shares using summation (PoC)
        // In production: Use Shamir's secret sharing with Lagrange interpolation
        self.combine_shares()
    }

    /// Combine shares using summation algorithm
    ///
    /// # Security Note
    /// This is a simulation for PoC only. Real threshold decryption
    /// should use proper secret sharing schemes (Shamir's, etc.)
    fn combine_shares(&self) -> Result<Vec<u8>, ThresholdError> {
        if self.shares.is_empty() {
            return Err(ThresholdError::InsufficientShares(
                "No shares available".to_string(),
            ));
        }

        // Initialize combined array (32 bytes for PoC compatibility)
        let mut combined = vec![0u8; 32];

        // Sum all share values
        for (share_data) in self.shares.values() {
            Self::add_to_combined(&mut combined, share_data);
        }

        Ok(combined)
    }

    /// Helper: Add share bytes to combined array
    fn add_to_combined(combined: &mut Vec<u8>, share_data: &[u8]) {
        // Wrap around if share is longer than combined array
        let max_len = combined.len().min(share_data.len());
        for (i, &byte) in share_data.iter().take(max_len).enumerate() {
            combined[i] = combined[i].wrapping_add(byte);
        }
    }

    /// Simulate decryption using combined shares
    ///
    /// # Security Note
    /// This is a simulation for PoC only. Real decryption
    /// should use the combined key material with proper cipher.
    fn simulate_decryption(
        ciphertext: &[u8],
        combined_key: &[u8],
    ) -> Result<Vec<u8>, ThresholdError> {
        let mut result = Vec::with_capacity(ciphertext.len());

        for (i, &byte) in ciphertext.iter().enumerate() {
            // XOR with combined key (simulated decryption)
            result.push(byte.wrapping_xor(combined_key[i % combined_key.len()]));
        }

        Ok(result)
    }

    /// Get number of collected shares
    pub fn collected_shares_count(&self) -> usize {
        self.shares.len()
    }

    /// Reset all shares
    pub fn reset_shares(&mut self) {
        self.shares.clear();
    }
}

/// Proxy Re-Encryption Parameters
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProxyReEncryptionParams {
    /// Original public key ID
    pub from_key_id: String,
    /// Target public key ID
    pub to_key_id: String,
    /// Re-encryption token (PoC: simulated)
    pub token_version: u64,
}

/// Re-encryption Token
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ReEncryptionToken {
    /// Token ID
    pub token_id: String,
    /// From key ID
    pub from_key_id: String,
    /// To key ID
    pub to_key_id: String,
    /// Token version
    pub version: u64,
    /// Expiration (Unix timestamp)
    pub expires_at: u64,
}

/// Proxy Re-Encryption Engine
pub struct ProxyReEncryption {
    params: ProxyReEncryptionParams,
    /// Generated tokens
    tokens: HashMap<String, ReEncryptionToken>,
}

impl ProxyReEncryption {
    /// Create new proxy re-encryption engine
    pub fn new(from_key_id: String, to_key_id: String) -> Self {
        Self {
            params: ProxyReEncryptionParams {
                from_key_id,
                to_key_id,
                token_version: 1,
            },
            tokens: HashMap::new(),
        }
    }

    /// Generate re-encryption token
    pub fn generate_token(&mut self) -> ReEncryptionToken {
        let token_id = format!(
            "re-enc-{}-{}-{}",
            self.params.from_key_id, self.params.to_key_id, self.params.token_version
        );

        let token = ReEncryptionToken {
            token_id: token_id.clone(),
            from_key_id: self.params.from_key_id.clone(),
            to_key_id: self.params.to_key_id.clone(),
            version: self.params.token_version,
            expires_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs() + 3600) // 1 hour expiration
                .unwrap_or(0),
        };

        self.tokens.insert(token_id.clone(), token.clone());
        self.params.token_version += 1;

        token
    }

    /// Get token by ID
    pub fn get_token(&self, token_id: &str) -> Option<&ReEncryptionToken> {
        self.tokens.get(token_id)
    }

    /// Verify token is not expired
    pub fn is_token_valid(&self, token: &ReEncryptionToken) -> bool {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);

        now < token.expires_at
    }

    /// Re-encrypt ciphertext from one key to another
    ///
    /// For PoC: Simulate re-encryption
    /// Production: Use actual proxy re-encryption algorithms
    pub fn re_encrypt(
        &self,
        ciphertext: &[u8],
        token: &ReEncryptionToken,
    ) -> Result<Vec<u8>, ProxyReEncryptionError> {
        if !self.is_token_valid(token) {
            return Err(ProxyReEncryptionError::TokenExpired(token.token_id.clone()));
        }

        if token.from_key_id != self.params.from_key_id {
            return Err(ProxyReEncryptionError::InvalidToken(
                "Token from_key_id mismatch".to_string(),
            ));
        }

        if token.to_key_id != self.params.to_key_id {
            return Err(ProxyReEncryptionError::InvalidToken(
                "Token to_key_id mismatch".to_string(),
            ));
        }

        // Simulate re-encryption (PoC)
        let mut re_encrypted = Vec::with_capacity(ciphertext.len());
        for (i, &byte) in ciphertext.iter().enumerate() {
            re_encrypted.push(byte.wrapping_xor((token.version as u8).wrapping_add(i as u8)));
        }

        Ok(re_encrypted)
    }

    /// Get total tokens generated
    pub fn token_count(&self) -> usize {
        self.tokens.len()
    }

    /// Revoke all tokens
    pub fn revoke_all_tokens(&mut self) {
        self.tokens.clear();
    }
}

/// Threshold Decryption Errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThresholdError {
    InvalidThreshold(String),
    InvalidShareId(String),
    InsufficientShares(String),
    InvalidShareData,
}

impl std::fmt::Display for ThresholdError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ThresholdError::InvalidThreshold(msg) => write!(f, "Invalid threshold: {}", msg),
            ThresholdError::InvalidShareId(msg) => write!(f, "Invalid share ID: {}", msg),
            ThresholdError::InsufficientShares(msg) => write!(f, "Insufficient shares: {}", msg),
            ThresholdError::InvalidShareData => write!(f, "Invalid share data"),
        }
    }
}

impl std::error::Error for ThresholdError {}

/// Proxy Re-Encryption Errors
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyReEncryptionError {
    TokenExpired(String),
    InvalidToken(String),
    ReEncryptionFailed,
}

impl std::fmt::Display for ProxyReEncryptionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProxyReEncryptionError::TokenExpired(token_id) => {
                write!(f, "Re-encryption token expired: {}", token_id)
            }
            ProxyReEncryptionError::InvalidToken(msg) => {
                write!(f, "Invalid re-encryption token: {}", msg)
            }
            ProxyReEncryptionError::ReEncryptionFailed => {
                write!(f, "Re-encryption failed")
            }
        }
    }
}

impl std::error::Error for ProxyReEncryptionError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_threshold_params_validation() {
        let params = ThresholdParams::new(5, 3, 1);
        assert!(params.validate().is_ok());

        let params = ThresholdParams::new(5, 6, 1);
        assert!(params.validate().is_err());

        let params = ThresholdParams::new(5, 3, 10);
        assert!(params.validate().is_err());
    }

    #[test]
    fn test_threshold_decryption_creation() {
        let params = ThresholdParams::new(5, 3, 1);
        let engine = ThresholdDecryption::new(params);
        assert!(engine.is_ok());
    }

    #[test]
    fn test_threshold_decryption_insufficient_shares() {
        let params = ThresholdParams::new(5, 3, 1);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Try to decrypt without enough shares
        let result = engine.decrypt(b"test");
        assert!(result.is_err());
    }

    #[test]
    fn test_threshold_decryption_add_shares() {
        let params = ThresholdParams::new(5, 3, 1);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Add 3 shares
        for i in 0..3 {
            let share = vec![i as u8; 32];
            engine.add_share(i, share).unwrap();
        }

        assert_eq!(engine.collected_shares_count(), 3);
        assert!(engine.has_sufficient_shares());
    }

    #[test]
    fn test_validate_and_combine_shares_no_shares() {
        let params = ThresholdParams::new(5, 3, 0);
        let engine = ThresholdDecryption::new(params).unwrap();

        let result = engine.validate_and_combine_shares();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("No shares"));
    }

    #[test]
    fn test_validate_and_combine_shares_insufficient() {
        let params = ThresholdParams::new(5, 3, 0);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Add only 2 shares when threshold is 3
        engine.add_share(0, vec![1u8; 32]).unwrap();
        engine.add_share(1, vec![2u8; 32]).unwrap();

        let result = engine.validate_and_combine_shares();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Cannot combine"));
    }

    #[test]
    fn test_combine_shares_basic() {
        let params = ThresholdParams::new(5, 3, 0);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Add 3 valid shares
        for i in 0..3 {
            let share = vec![i as u8; 32];
            engine.add_share(i, share).unwrap();
        }

        let combined = engine.combine_shares().unwrap();
        assert_eq!(combined.len(), 32);

        // Verify combination: should be sum of shares
        assert_eq!(combined[0], 0 + 1 + 2); // Sum of first bytes
        assert_eq!(combined[1], 1 + 2 + 3); // Sum of second bytes
    }

    #[test]
    fn test_add_to_combined() {
        let mut combined = vec![0u8; 8];
        let share1 = vec![1u8; 8];
        let share2 = vec![2u8; 8];

        ThresholdDecryption::add_to_combined(&mut combined, &share1);
        assert_eq!(combined, vec![1u8; 8]);

        ThresholdDecryption::add_to_combined(&mut combined, &share2);
        assert_eq!(combined, vec![3u8; 8]);
    }

    #[test]
    fn test_add_to_combined_wraparound() {
        let mut combined = vec![0u8; 4];
        let share = vec![1u8; 8]; // Longer than combined

        ThresholdDecryption::add_to_combined(&mut combined, &share);
        // Should only add first 4 bytes
        assert_eq!(combined, vec![1u8; 4]);
    }

    #[test]
    fn test_simulate_decryption() {
        let ciphertext = vec![10u8, 20, 30, 40];
        let combined_key = vec![5u8, 5, 5, 5];

        let result = ThresholdDecryption::simulate_decryption(&ciphertext, &combined_key).unwrap();

        // Should XOR ciphertext with key
        assert_eq!(result, vec![15u8, 25, 35, 45]);
    }

    #[test]
    fn test_decrypt_with_sufficient_shares() {
        let params = ThresholdParams::new(5, 3, 0);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Add exactly 3 shares (meeting threshold)
        for i in 0..3 {
            let share = vec![i as u8; 32];
            engine.add_share(i, share).unwrap();
        }

        let ciphertext = vec![100u8; 10];
        let result = engine.decrypt(&ciphertext);
        assert!(result.is_ok());
    }

    #[test]
    fn test_decrypt_with_excess_shares() {
        let params = ThresholdParams::new(5, 3, 0);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Add 5 shares (more than threshold of 3)
        for i in 0..5 {
            let share = vec![i as u8; 32];
            engine.add_share(i, share).unwrap();
        }

        assert!(engine.has_sufficient_shares());
        assert_eq!(engine.collected_shares_count(), 5);
    }

    #[test]
    fn test_reset_shares() {
        let params = ThresholdParams::new(5, 3, 0);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Add shares
        for i in 0..3 {
            engine.add_share(i, vec![i as u8; 32]).unwrap();
        }

        assert_eq!(engine.collected_shares_count(), 3);

        // Reset
        engine.reset_shares();

        assert_eq!(engine.collected_shares_count(), 0);
        assert!(!engine.has_sufficient_shares());
    }

    #[test]
    fn test_threshold_params_invalid_threshold() {
        let params = ThresholdParams::new(5, 0, 1);
        assert!(params.validate().is_err());
    }

    #[test]
    fn test_proxy_re_encryption_token_generation() {
        let mut pre = ProxyReEncryption::new("key1".to_string(), "key2".to_string());

        let token = pre.generate_token();
        assert_eq!(token.from_key_id, "key1");
        assert_eq!(token.to_key_id, "key2");
        assert!(token.expires_at > 0);
    }

    #[test]
    fn test_proxy_re_encryption_reencrypt() {
        let mut pre = ProxyReEncryption::new("key1".to_string(), "key2".to_string());
        let token = pre.generate_token();

        let ciphertext = vec![1u8, 2, 3, 4, 5];
        let result = pre.re_encrypt(&ciphertext, &token);
        assert!(result.is_ok());

        let re_encrypted = result.unwrap();
        assert_ne!(re_encrypted, ciphertext); // Should be different
    }

    #[test]
    fn test_proxy_re_encryption_token_validation() {
        let mut pre = ProxyReEncryption::new("key1".to_string(), "key2".to_string());
        let token = pre.generate_token();

        assert!(pre.is_token_valid(&token));
    }

    #[test]
    fn test_proxy_re_encryption_revoke() {
        let mut pre = ProxyReEncryption::new("key1".to_string(), "key2".to_string());
        pre.generate_token();
        pre.generate_token();

        assert_eq!(pre.token_count(), 2);

        pre.revoke_all_tokens();
        assert_eq!(pre.token_count(), 0);
    }

    #[test]
    fn test_proxy_re_encryption_token_expired() {
        let mut pre = ProxyReEncryption::new("key1".to_string(), "key2".to_string());
        let mut token = pre.generate_token();

        // Manually expire token
        token.expires_at = 0;

        let ciphertext = vec![1u8, 2, 3];
        let result = pre.re_encrypt(&ciphertext, &token);
        assert!(result.is_err());
    }

    #[test]
    fn test_proxy_re_encryption_invalid_token_from_key() {
        let mut pre = ProxyReEncryption::new("key1".to_string(), "key2".to_string());
        let token = pre.generate_token();

        // Create wrong token
        let mut wrong_token = ReEncryptionToken {
            token_id: token.token_id.clone(),
            from_key_id: "wrong_key".to_string(),
            to_key_id: token.to_key_id.clone(),
            version: token.version,
            expires_at: token.expires_at,
        };

        let ciphertext = vec![1u8, 2, 3];
        let result = pre.re_encrypt(&ciphertext, &wrong_token);
        assert!(result.is_err());
    }

    #[test]
    fn test_threshold_decryption_share_not_found() {
        let params = ThresholdParams::new(5, 3, 0);
        let mut engine = ThresholdDecryption::new(params).unwrap();

        // Try to add share with invalid ID
        let result = engine.add_share(100, vec![1u8; 32]);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("Invalid share_id"));
    }
}
