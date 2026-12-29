//! Strongly-typed identifiers for cryptographic and network entities
//!
//! This module defines Newtype wrappers around primitive types to provide
//! compile-time safety and prevent confusion between different identifier types.
//!
//! # Security Benefits
//! - Compile-time distinction between PeerId, BlockHash, and TxId
//! - Validation in constructors (fail-fast on invalid data)
//! - Reduced heap allocations for immutable identifiers
//! - Type-safe comparisons without runtime validation

use std::fmt::{self, Display, Formatter};
use std::hash::{Hash, Hasher};
use libp2p::PeerId;
use serde::{Deserialize, Serialize};

// =============================================================================
// ValidatorId - Unique validator identifier in P2P network
// =============================================================================

/// Unique validator identifier in the P2P network
/// 
/// Newtype wrapper around PeerId that provides compile-time safety.
/// Prevents confusion between validator IDs and other string identifiers.
/// 
/// # Examples
/// ```
/// use libp2p::PeerId;
/// use ebpf_node::config::types::ValidatorId;
/// 
/// let peer_id = PeerId::random();
/// let validator_id = ValidatorId::from_peer_id(peer_id);
/// assert_eq!(validator_id.as_peer_id(), &peer_id);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValidatorId(pub PeerId);

impl ValidatorId {
    /// Create ValidatorId from PeerId
    pub fn from_peer_id(peer_id: PeerId) -> Self {
        Self(peer_id)
    }

    /// Get reference to inner PeerId
    pub fn as_peer_id(&self) -> &PeerId {
        &self.0
    }

    /// Convert to PeerId (consumes Self)
    pub fn into_peer_id(self) -> PeerId {
        self.0
    }

    /// Create from base58 string (with validation)
    pub fn from_base58(s: &str) -> Result<Self, anyhow::Error> {
        PeerId::from_base58(s)
            .map(Self)
            .map_err(|e| anyhow::anyhow!("Invalid PeerId base58: {}", e))
    }

    /// Get base58 encoding
    pub fn to_base58(&self) -> String {
        self.0.to_base58()
    }

    /// Get debug representation (truncated)
    pub fn to_debug(&self) -> String {
        let s = self.to_base58();
        if s.len() > 12 {
            format!("{}...{}", &s[..6], &s[s.len() - 6..])
        } else {
            s
        }
    }
}

impl Display for ValidatorId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_base58())
    }
}

impl From<ValidatorId> for String {
    fn from(val: ValidatorId) -> Self {
        val.to_base58()
    }
}

impl From<&ValidatorId> for String {
    fn from(val: &ValidatorId) -> Self {
        val.to_base58()
    }
}

// =============================================================================
// BlockHash - Block hash (32 bytes, BLAKE3 result)
// =============================================================================

/// Hash of a block (32 bytes, BLAKE3 result)
/// 
/// Newtype wrapper that ensures compile-time distinction from other hashes.
/// Prevents accidental use of transaction hashes or other 32-byte values
/// where block hash is expected.
/// 
/// # Examples
/// ```
/// use ebpf_node::config::types::BlockHash;
/// 
/// let hash_bytes = [0u8; 32];
/// let block_hash = BlockHash::from_bytes(hash_bytes);
/// let hex = block_hash.to_hex();
/// assert_eq!(hex.len(), 64); // 32 bytes = 64 hex chars
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockHash(pub [u8; 32]);

impl BlockHash {
    /// Create BlockHash from 32-byte array
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    /// Create BlockHash from hex string
    pub fn from_hex(s: &str) -> Result<Self, anyhow::Error> {
        let hex = s.trim_start_matches("0x");
        let bytes = hex::decode(hex)
            .map_err(|e| anyhow::anyhow!("Invalid hex for BlockHash: {}", e))?;
        
        if bytes.len() != 32 {
            return Err(anyhow::anyhow!(
                "BlockHash must be 32 bytes, got {} bytes",
                bytes.len()
            ));
        }

        let mut arr = [0u8; 32];
        arr.copy_from_slice(&bytes);
        Ok(Self(arr))
    }

    /// Convert to hex string
    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }

    /// Convert to hex string with "0x" prefix
    pub fn to_hex_prefix(&self) -> String {
        format!("0x{}", self.to_hex())
    }

    /// Get reference to inner bytes
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Convert to [u8; 32]
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0
    }

    /// Create genesis block hash
    pub fn genesis() -> Self {
        Self([0u8; 32])
    }
}

impl Serialize for BlockHash {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_hex_prefix())
    }
}

impl<'de> Deserialize<'de> for BlockHash {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::de::Error;
        let s = String::deserialize(deserializer)?;
        Self::from_hex(&s).map_err(Error::custom)
    }
}

impl Hash for BlockHash {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl Display for BlockHash {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_hex())
    }
}

impl From<BlockHash> for String {
    fn from(val: BlockHash) -> Self {
        val.to_hex_prefix()
    }
}

impl From<&BlockHash> for String {
    fn from(val: &BlockHash) -> Self {
        val.to_hex_prefix()
    }
}

impl From<[u8; 32]> for BlockHash {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

// =============================================================================
// TxId - Transaction identifier
// =============================================================================

/// Transaction identifier
/// 
/// Newtype wrapper that validates transaction ID format at construction.
/// Prevents empty or malformed transaction IDs from entering the system.
/// 
/// # Examples
/// ```
/// use ebpf_node::config::types::TxId;
/// 
/// let tx_id = TxId::new("tx_001".to_string()).unwrap();
/// // Invalid: too short
/// assert!(TxId::new("".to_string()).is_err());
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TxId(pub String);

impl TxId {
    /// Create new TxId with validation
    /// 
    /// # Validation Rules
    /// - Must not be empty
    /// - Maximum length: 64 characters (to prevent overly long IDs)
    /// - Should follow consistent naming convention (e.g., "tx_001", "sha256:...")
    /// 
    /// # Errors
    /// Returns `anyhow::Error` if validation fails
    pub fn new(id: String) -> Result<Self, anyhow::Error> {
        if id.is_empty() {
            return Err(anyhow::anyhow!("TxId cannot be empty"));
        }
        
        if id.len() > 64 {
            return Err(anyhow::anyhow!(
                "TxId too long: {} chars (max 64)",
                id.len()
            ));
        }

        // Additional validation for specific formats if needed
        // For now, accept any non-empty, reasonable-length string

        Ok(Self(id))
    }

    /// Create TxId from hex string (SHA-256 hash)
    pub fn from_hash(hex_hash: &str) -> Result<Self, anyhow::Error> {
        let hex = hex_hash.trim_start_matches("0x");
        
        if hex.len() != 64 {
            return Err(anyhow::anyhow!(
                "TxId hash must be 64 hex chars (32 bytes), got {}",
                hex.len()
            ));
        }

        // Validate hex
        if hex.chars().any(|c| !c.is_ascii_hexdigit()) {
            return Err(anyhow::anyhow!("TxId hash contains invalid hex characters"));
        }

        Ok(Self(hex_hash.to_string()))
    }

    /// Get inner string reference
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Check if starts with prefix
    pub fn starts_with(&self, prefix: &str) -> bool {
        self.0.starts_with(prefix)
    }
}

impl Display for TxId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<TxId> for String {
    fn from(val: TxId) -> Self {
        val.0
    }
}

impl From<&TxId> for String {
    fn from(val: &TxId) -> Self {
        val.0.clone()
    }
}

// =============================================================================
// VoteId - Vote identifier (for tracking votes in consensus)
// =============================================================================

/// Unique identifier for a vote in consensus
/// 
/// Similar to TxId but specifically for vote tracking.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct VoteId(pub String);

impl VoteId {
    /// Create new VoteId
    pub fn new(id: String) -> Result<Self, anyhow::Error> {
        if id.is_empty() {
            return Err(anyhow::anyhow!("VoteId cannot be empty"));
        }
        Ok(Self(id))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Display for VoteId {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<VoteId> for String {
    fn from(val: VoteId) -> Self {
        val.0
    }
}

impl From<&VoteId> for String {
    fn from(val: &VoteId) -> Self {
        val.0.clone()
    }
}

// =============================================================================
// Conversion Utilities
// =============================================================================

/// Extension trait for converting between strong types and strings
pub trait StrongIdToString {
    fn to_string_strict(&self) -> String;
}

impl StrongIdToString for ValidatorId {
    fn to_string_strict(&self) -> String {
        self.to_base58()
    }
}

impl StrongIdToString for BlockHash {
    fn to_string_strict(&self) -> String {
        self.to_hex_prefix()
    }
}

impl StrongIdToString for TxId {
    fn to_string_strict(&self) -> String {
        self.0.clone()
    }
}

impl StrongIdToString for VoteId {
    fn to_string_strict(&self) -> String {
        self.0.clone()
    }
}
