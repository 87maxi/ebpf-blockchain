//! Timeout Management - Consensus round timeout handling
//!
//! Manages timeouts for each consensus state with configurable durations

use std::time::{Duration, Instant};
use serde::{Deserialize, Serialize};

// =============================================================================
// Configuración de Timeouts
// =============================================================================

/// Configuración de timeouts para el consenso
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutConfig {
    /// Timeout para estado Propose
    pub propose_timeout: Duration,
    /// Timeout para estado PreVote
    pub prevote_timeout: Duration,
    /// Timeout para estado PreCommit
    pub precommit_timeout: Duration,
    /// Timeout para estado ViewChange
    pub view_change_timeout: Duration,
    /// Timeout mínimo global
    pub min_timeout: Duration,
    /// Timeout máximo global
    pub max_timeout: Duration,
}

impl Default for TimeoutConfig {
    fn default() -> Self {
        Self {
            propose_timeout: Duration::from_secs(5),
            prevote_timeout: Duration::from_secs(3),
            precommit_timeout: Duration::from_secs(3),
            view_change_timeout: Duration::from_secs(5),
            min_timeout: Duration::from_secs(1),
            max_timeout: Duration::from_secs(60),
        }
    }
}

impl TimeoutConfig {
    /// Get timeout for specific state
    pub fn for_state(&self, state: &crate::p2p::consensus::state::ConsensusState) -> Duration {
        match state {
            crate::p2p::consensus::state::ConsensusState::Propose => self.propose_timeout,
            crate::p2p::consensus::state::ConsensusState::PreVote => self.prevote_timeout,
            crate::p2p::consensus::state::ConsensusState::PreCommit => self.precommit_timeout,
            crate::p2p::consensus::state::ConsensusState::Commit => Duration::from_secs(1),
            crate::p2p::consensus::state::ConsensusState::Timeout => self.min_timeout,
            crate::p2p::consensus::state::ConsensusState::ViewChange => self.view_change_timeout,
        }
    }

    /// Validate timeout is within bounds
    pub fn validate(&self) -> bool {
        self.min_timeout <= self.propose_timeout
            && self.min_timeout <= self.prevote_timeout
            && self.min_timeout <= self.precommit_timeout
            && self.min_timeout <= self.view_change_timeout
            && self.view_change_timeout <= self.max_timeout
    }
}

// =============================================================================
// Gestión de Timeouts
// =============================================================================

/// Timeout manager for consensus rounds
#[derive(Debug, Clone)]
pub struct TimeoutManager {
    config: TimeoutConfig,
    current_timeout: Duration,
    start_time: Instant,
    active: bool,
}

impl TimeoutManager {
    /// Create new timeout manager
    pub fn new(config: TimeoutConfig) -> Self {
        Self {
            config,
            current_timeout: Duration::ZERO,
            start_time: Instant::now(),
            active: false,
        }
    }

    /// Start timeout for specific state
    pub fn start(&mut self, state: &crate::p2p::consensus::state::ConsensusState) {
        self.current_timeout = self.config.for_state(state);
        self.start_time = Instant::now();
        self.active = true;
    }

    /// Check if timeout has expired
    pub fn has_expired(&self) -> bool {
        if !self.active {
            return false;
        }
        Instant::now().duration_since(self.start_time) >= self.current_timeout
    }

    /// Get remaining time
    pub fn remaining_time(&self) -> Duration {
        if !self.active {
            return Duration::ZERO;
        }
        let elapsed = Instant::now().duration_since(self.start_time);
        if elapsed >= self.current_timeout {
            Duration::ZERO
        } else {
            self.current_timeout - elapsed
        }
    }

    /// Reset timeout
    pub fn reset(&mut self) {
        self.active = false;
        self.start_time = Instant::now();
        self.current_timeout = Duration::ZERO;
    }

    /// Get timeout config
    pub fn config(&self) -> TimeoutConfig {
        self.config
    }

    /// Set custom timeout
    pub fn set_timeout(&mut self, timeout: Duration) {
        self.current_timeout = timeout;
    }

    /// Check if timeout is active
    pub fn is_active(&self) -> bool {
        self.active
    }
}

impl Default for TimeoutManager {
    fn default() -> Self {
        Self::new(TimeoutConfig::default())
    }
}

// =============================================================================
// Timeout Event
// =============================================================================

/// Timeout event for consensus state
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeoutEvent {
    /// State that timed out
    pub state: crate::p2p::consensus::state::ConsensusState,
    /// Timestamp of timeout
    pub timestamp: Instant,
    /// Duration before timeout
    pub timeout_duration: Duration,
    /// Actual duration waited
    pub actual_duration: Duration,
    /// Block height
    pub height: u64,
}

impl TimeoutEvent {
    /// Create new timeout event
    pub fn new(
        state: crate::p2p::consensus::state::ConsensusState,
        timeout_duration: Duration,
        actual_duration: Duration,
        height: u64,
    ) -> Self {
        Self {
            state,
            timestamp: Instant::now(),
            timeout_duration,
            actual_duration,
            height,
        }
    }

    /// Timeout duration exceeded?
    pub fn is_significant(&self) -> bool {
        self.actual_duration > self.timeout_duration * 2
    }
}

// =============================================================================
// Legacy Timeout Functions (for backward compatibility)
// =============================================================================

use std::sync::Arc;
use crate::config::NodeState;

/// Check if consensus round has timed out (legacy compatibility)
#[deprecated(since = "0.2.0", note = "Use TimeoutManager instead")]
pub fn check_consensus_timeout(node_state: &NodeState, tx_id: &str) -> bool {
    let timeout_key = format!("consensus_timeout:{}", tx_id);
    const CONSENSUS_ROUND_TIMEOUT_SECS: u64 = 30;

    if let Ok(Some(timeout_bytes)) = node_state.db.get(timeout_key.as_bytes()) {
        if let Ok(timeout_arr) = <[u8; 8]>::try_from(timeout_bytes.to_vec()) {
            let timeout_timestamp = u64::from_be_bytes(timeout_arr);
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);

            if now.saturating_sub(timeout_timestamp) > CONSENSUS_ROUND_TIMEOUT_SECS {
                log_timeout_event(tx_id);
                cleanup_stale_votes(node_state, tx_id);
                let _ = node_state.db.delete(timeout_key.as_bytes());
                return true;
            }
        }
    }
    false
}

/// Set consensus timeout marker for a transaction (legacy)
#[deprecated(since = "0.2.0", note = "Use TimeoutManager instead")]
pub fn set_consensus_timeout(node_state: &NodeState, tx_id: &str) {
    let timeout_key = format!("consensus_timeout:{}", tx_id);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    if node_state.db.get(timeout_key.as_bytes()).ok().flatten().is_none() {
        let _ = node_state.db.put(&timeout_key, now.to_be_bytes());
    }
}

/// Log timeout event
#[deprecated(since = "0.2.0", note = "Use TimeoutManager event logging")]
fn log_timeout_event(tx_id: &str) {
    tracing::info!(
        event = "consensus_round_timeout",
        tx_id = %tx_id,
        timeout_secs = 30,
        "Consensus round timed out, resetting vote tracking"
    );
}

/// Clean up stale vote data for a tx_id (legacy)
#[deprecated(since = "0.2.0", note = "Use TimeoutManager cleanup")]
pub fn cleanup_stale_votes(node_state: &NodeState, tx_id: &str) {
    let iter = node_state.db.iterator(rocksdb::IteratorMode::Start);
    let keys_to_delete: Vec<Vec<u8>> = iter
        .filter_map(|item| {
            item.ok().and_then(|(k, _)| {
                if let Ok(key_str) = String::from_utf8(k.to_vec()) {
                    if key_str.starts_with(&format!("votes:{}:", tx_id)) {
                        Some(k.to_vec())
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
        })
        .collect();

    for key in &keys_to_delete {
        let _ = node_state.db.delete(key);
    }
}
