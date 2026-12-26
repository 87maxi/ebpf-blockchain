//! Quorum Calculation - 2/3 + 1 majority voting
//!
//! Implements dynamic quorum calculation based on validator count
//! and quorum verification for consensus decisions

use serde::{Deserialize, Serialize};

// =============================================================================
// Configuración de Quórum
// =============================================================================

/// Configuración de quórum para el consenso
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuorumConfig {
    /// Total de validadores
    pub total_validators: u64,
    /// Factor de quórum (2/3 + 1 por defecto)
    pub quorum_factor: f64,
    /// Minimo de validadores para iniciar consenso
    pub min_validators: u64,
}

impl QuorumConfig {
    /// Create new quorum config with 2/3 factor
    pub fn new(total_validators: u64) -> Self {
        Self {
            total_validators,
            quorum_factor: 2.0 / 3.0,
            min_validators: 3, // Minimum validators needed
        }
    }

    /// Calculate required quorum size
    pub fn calculate_quorum(&self) -> u64 {
        if self.total_validators < self.min_validators {
            return 0;
        }
        
        // Quorum = (validators * 2 / 3) + 1
        let base = (self.total_validators as f64 * self.quorum_factor) as u64;
        base + 1
    }

    /// Calculate voting power needed for decision
    pub fn calculate_decision_power(&self) -> u64 {
        // 2/3 + 1 for agreement
        self.calculate_quorum()
    }

    /// Calculate minimum power to block
    pub fn calculate_block_power(&self) -> u64 {
        // Can block with just over 1/3
        let total = self.total_validators;
        (total as f64 / 3.0) as u64 + 1
    }

    /// Verificar si es posible alcanzar quórum
    pub fn is_quorum_possible(&self) -> bool {
        self.total_validators >= self.min_validators
    }
}

// =============================================================================
// Cálculo de Quórum
// =============================================================================

/// Calculadora de quórum
#[derive(Debug, Clone)]
pub struct QuorumCalculator {
    config: QuorumConfig,
}

impl QuorumCalculator {
    /// Create new quorum calculator
    pub fn new(config: QuorumConfig) -> Self {
        Self { config }
    }

    /// Calculate required votes for this consensus round
    pub fn required_votes(&self) -> u64 {
        self.config.calculate_quorum()
    }

    /// Calculate required votes for view change
    pub fn required_view_change_votes(&self) -> u64 {
        // View change requires 2/3 + 1
        self.config.calculate_quorum()
    }

    /// Verificar si se ha alcanzado quórum
    pub fn has_quorum(&self, votes: u64) -> bool {
        votes >= self.required_votes()
    }

    /// Calcular porcentaje de quórum alcanzado
    pub fn quorum_percentage(&self, votes: u64) -> f64 {
        if self.config.total_validators == 0 {
            return 0.0;
        }
        (votes as f64 / self.config.total_validators as f64) * 100.0
    }

    /// Calcular poder de votación restante para quórum
    pub fn remaining_votes_needed(&self, current_votes: u64) -> u64 {
        let required = self.required_votes();
        if current_votes >= required {
            0
        } else {
            required - current_votes
        }
    }
}

impl Default for QuorumCalculator {
    fn default() -> Self {
        Self::new(QuorumConfig::new(3)) // Minimum config
    }
}

// =============================================================================
// Verificación de Votos
// =============================================================================

/// Verificación de votos para decisión de consenso
pub struct VoteVerifier {
    quorum: QuorumCalculator,
    votes: std::collections::HashMap<u64, u64>, // voter_id -> vote_count
}

impl VoteVerifier {
    /// Create new vote verifier
    pub fn new(quorum: QuorumCalculator) -> Self {
        Self {
            quorum,
            votes: std::collections::HashMap::new(),
        }
    }

    /// Add vote from validator
    pub fn add_vote(&mut self, voter_id: u64, vote_count: u64) {
        *self.votes.entry(voter_id).or_insert(0) += vote_count;
    }

    /// Remove vote (for view change or timeout)
    pub fn remove_vote(&mut self, voter_id: u64) {
        self.votes.remove(&voter_id);
    }

    /// Get current vote count
    pub fn total_votes(&self) -> u64 {
        self.votes.values().sum()
    }

    /// Verificar si se ha alcanzado quórum
    pub fn has_quorum(&self) -> bool {
        self.quorum.has_quorum(self.total_votes())
    }

    /// Get votes count
    pub fn vote_count(&self) -> u64 {
        self.votes.len() as u64
    }

    /// Get quorum threshold
    pub fn threshold(&self) -> u64 {
        self.quorum.required_votes()
    }

    /// Clear all votes
    pub fn clear(&mut self) {
        self.votes.clear();
    }
}

impl Default for VoteVerifier {
    fn default() -> Self {
        Self::new(QuorumCalculator::default())
    }
}
