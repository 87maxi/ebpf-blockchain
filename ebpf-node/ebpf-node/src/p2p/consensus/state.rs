//! Consensus State Machine - State definitions and transitions
//!
//! Defines the states of the consensus process and their transitions

use serde::{Deserialize, Serialize};

// =============================================================================
// Estados de la Máquina de Consenso
// =============================================================================

/// Estado actual de la máquina de consenso
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConsensusState {
    /// Propone el bloque (propagando a la red)
    Propose,
    /// Fase de pre-votación (validadores votan si aceptan el bloque)
    PreVote,
    /// Fase de pre-compromiso (validadores comprometen votar sí)
    PreCommit,
    /// Bloque confirmado y añadido a la cadena
    Commit,
    /// Timeout en algún estado
    Timeout,
    /// Round fallido, cambiando a siguiente view
    ViewChange,
}

impl ConsensusState {
    /// Nombre human-readable del estado
    pub fn name(&self) -> &'static str {
        match self {
            ConsensusState::Propose => "Propose",
            ConsensusState::PreVote => "PreVote",
            ConsensusState::PreCommit => "PreCommit",
            ConsensusState::Commit => "Commit",
            ConsensusState::Timeout => "Timeout",
            ConsensusState::ViewChange => "ViewChange",
        }
    }

    /// Obtener timeout predeterminado para este estado
    pub fn default_timeout(&self) -> std::time::Duration {
        match self {
            ConsensusState::Propose => std::time::Duration::from_secs(5),
            ConsensusState::PreVote => std::time::Duration::from_secs(3),
            ConsensusState::PreCommit => std::time::Duration::from_secs(3),
            ConsensusState::Commit => std::time::Duration::from_secs(1),
            ConsensusState::Timeout => std::time::Duration::from_secs(1),
            ConsensusState::ViewChange => std::time::Duration::from_secs(5),
        }
    }

    /// Verificar si el estado es terminal
    pub fn is_terminal(&self) -> bool {
        matches!(self, ConsensusState::Commit | ConsensusState::Timeout)
    }

    /// Verificar si se puede transicionar desde este estado
    pub fn can_transition_to(&self, next: &ConsensusState) -> bool {
        match self {
            ConsensusState::Propose => matches!(next, Self::PreVote | Self::Timeout | Self::ViewChange),
            ConsensusState::PreVote => matches!(next, Self::PreCommit | Self::Timeout | Self::ViewChange),
            ConsensusState::PreCommit => matches!(next, Self::Commit | Self::Timeout | Self::ViewChange),
            ConsensusState::Commit => false, // Terminal state
            ConsensusState::Timeout => matches!(next, Self::Propose | Self::ViewChange),
            ConsensusState::ViewChange => matches!(next, Self::Propose),
        }
    }
}

// =============================================================================
// Máquina de Estados
// =============================================================================

/// State machine for consensus
#[derive(Debug, Clone)]
pub struct ConsensusStateMachine {
    current_state: ConsensusState,
    height: u64,
    view: u64,
}

impl ConsensusStateMachine {
    /// Create new state machine
    pub fn new() -> Self {
        Self {
            current_state: ConsensusState::Propose,
            height: 0,
            view: 0,
        }
    }

    /// Set current state
    pub fn set_state(&mut self, state: ConsensusState) {
        if self.current_state.can_transition_to(&state) {
            self.current_state = state;
        }
    }

    /// Get current state
    pub fn current_state(&self) -> ConsensusState {
        self.current_state
    }

    /// Get height
    pub fn height(&self) -> u64 {
        self.height
    }

    /// Increment height
    pub fn increment_height(&mut self) {
        self.height += 1;
    }

    /// Set height
    pub fn set_height(&mut self, height: u64) {
        self.height = height;
    }

    /// Get view
    pub fn view(&self) -> u64 {
        self.view
    }

    /// Increment view
    pub fn increment_view(&mut self) {
        self.view += 1;
    }

    /// Set view
    pub fn set_view(&mut self, view: u64) {
        self.view = view;
    }

    /// Reset to initial state
    pub fn reset(&mut self) {
        self.current_state = ConsensusState::Propose;
    }

    /// Check if consensus is complete
    pub fn is_complete(&self) -> bool {
        self.current_state.is_terminal()
    }
}

impl Default for ConsensusStateMachine {
    fn default() -> Self {
        Self::new()
    }
}
