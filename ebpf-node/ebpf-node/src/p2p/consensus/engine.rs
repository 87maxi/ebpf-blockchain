//! Consensus Engine - Main consensus engine implementation
//!
//! Orchestrates the consensus process through all states

use crate::config::types::block::{Block, BlockHeader, BlockSignature, SignatureType};
use crate::p2p::consensus::state::{ConsensusState, StateTransition};
use crate::p2p::consensus::quorum::{QuorumCalculator, QuorumConfig, VoteVerifier};
use crate::p2p::consensus::timeout::TimeoutManager;
use crate::p2p::consensus::view::{ViewChangeHandler, ViewState};
use libp2p::PeerId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

// =============================================================================
// Configuración del Motor de Consenso
// =============================================================================

/// Configuración del motor de consenso
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConsensusEngineConfig {
    /// Validadores activos
    pub validators: Vec<PeerId>,
    /// ID del validador actual
    pub validator_id: PeerId,
    /// Configuración de quórum
    pub quorum_config: QuorumConfig,
    /// Timeout configuration
    pub timeout_config: std::time::Duration,
    /// Maximum rounds before giving up
    pub max_rounds: u64,
}

impl Default for ConsensusEngineConfig {
    fn default() -> Self {
        Self {
            validators: Vec::new(),
            validator_id: PeerId::random(),
            quorum_config: QuorumConfig::new(3),
            timeout_config: std::time::Duration::from_secs(30),
            max_rounds: 10,
        }
    }
}

// =============================================================================
// Eventos de Consenso
// =============================================================================

/// Eventos del motor de consenso
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConsensusEvent {
    /// Propuesta de bloque recibida
    BlockProposal {
        height: u64,
        block_hash: [u8; 32],
        proposer: PeerId,
    },
    /// Pre-voto recibido
    PreVote {
        height: u64,
        validator: PeerId,
        accepted: bool,
    },
    /// Pre-commit recibido
    PreCommit {
        height: u64,
        validator: PeerId,
    },
    /// Bloque comprometido
    BlockCommitted {
        height: u64,
        block_hash: [u8; 32],
        signatures: Vec<BlockSignature>,
    },
    /// Timeout en consenso
    Timeout {
        height: u64,
        state: ConsensusState,
    },
    /// Cambio de vista iniciado
    ViewChange {
        old_view: u64,
        new_view: u64,
        reason: String,
    },
}

// =============================================================================
// Motor de Consenso
// =============================================================================

/// Motor principal de consenso PoS 2/3
#[derive(Debug)]
pub struct ConsensusEngine {
    /// Configuración del motor
    config: ConsensusEngineConfig,
    /// Estado actual
    state: ConsensusStateMachine,
    /// Calculadora de quórum
    quorum: QuorumCalculator,
    /// Verificador de votos
    vote_verifier: VoteVerifier,
    /// Manager de timeouts
    timeout_manager: TimeoutManager,
    /// Handler de view change
    view_handler: ViewChangeHandler,
    /// Canal de eventos
    event_tx: Option<mpsc::Sender<ConsensusEvent>>,
    /// Rounds realizados
    rounds: u64,
}

impl ConsensusEngine {
    /// Create new consensus engine
    pub fn new(config: ConsensusEngineConfig) -> Self {
        let quorum = QuorumCalculator::new(config.quorum_config);
        
        Self {
            config,
            state: ConsensusStateMachine::new(),
            quorum,
            vote_verifier: VoteVerifier::new(quorum.clone()),
            timeout_manager: TimeoutManager::default(),
            view_handler: ViewChangeHandler::new(0),
            event_tx: None,
            rounds: 0,
        }
    }

    /// Set event channel
    pub fn set_event_channel(&mut self, tx: mpsc::Sender<ConsensusEvent>) {
        self.event_tx = Some(tx);
    }

    /// Start consensus round
    pub async fn start_round(&mut self, block: &Block) -> Result<(), ConsensusError> {
        self.state.set_state(ConsensusState::Propose);
        self.timeout_manager.start(&ConsensusState::Propose);
        
        // Propagate block proposal
        if let Some(tx) = &self.event_tx {
            let _ = tx.send(ConsensusEvent::BlockProposal {
                height: block.height,
                block_hash: [0; 32], // TODO: compute block hash
                proposer: self.config.validator_id,
            }).await;
        }

        // Transition to PreVote after propose timeout
        self.state.set_state(ConsensusState::PreVote);
        self.timeout_manager.start(&ConsensusState::PreVote);

        Ok(())
    }

    /// Handle pre-vote from validator
    pub fn handle_prevote(&mut self, validator: PeerId, accepted: bool) {
        self.vote_verifier.add_vote(
            validator.to_bytes()[0..8].try_into().unwrap_or([0; 8])[0] as u64,
            if accepted { 1 } else { 0 },
        );

        if let Some(tx) = &self.event_tx {
            let _ = tx.send(ConsensusEvent::PreVote {
                height: self.state.height(),
                validator,
                accepted,
            });
        }
    }

    /// Handle pre-commit from validator
    pub fn handle_precommit(&mut self, validator: PeerId) {
        self.vote_verifier.add_vote(
            validator.to_bytes()[0..8].try_into().unwrap_or([0; 8])[0] as u64,
            1,
        );

        // Check if quorum reached
        if self.vote_verifier.has_quorum() {
            self.commit_block();
        }

        if let Some(tx) = &self.event_tx {
            let _ = tx.send(ConsensusEvent::PreCommit {
                height: self.state.height(),
                validator,
            });
        }
    }

    /// Commit the block
    fn commit_block(&mut self) {
        self.state.set_state(ConsensusState::Commit);
        self.rounds += 1;
    }

    /// Check for timeout
    pub fn check_timeout(&mut self) -> Option<ConsensusState> {
        if self.timeout_manager.has_expired() {
            let current_state = self.state.current_state();
            self.state.set_state(ConsensusState::Timeout);
            
            if let Some(tx) = &self.event_tx {
                let _ = tx.send(ConsensusEvent::Timeout {
                    height: self.state.height(),
                    state: current_state,
                });
            }

            Some(current_state)
        } else {
            None
        }
    }

    /// Initiate view change
    pub fn initiate_view_change(&mut self, reason: String) -> Option<ViewChangeEvent> {
        self.view_handler.initiate_view_change(reason, self.state.height())
    }

    /// Check if max rounds reached
    pub fn max_rounds_reached(&self) -> bool {
        self.rounds >= self.config.max_rounds
    }

    /// Get current state
    pub fn current_state(&self) -> ConsensusState {
        self.state.current_state()
    }

    /// Get height
    pub fn height(&self) -> u64 {
        self.state.height()
    }

    /// Get quorum required
    pub fn required_votes(&self) -> u64 {
        self.quorum.required_votes()
    }

    /// Get current votes
    pub fn current_votes(&self) -> u64 {
        self.vote_verifier.total_votes()
    }

    /// Reset engine state
    pub fn reset(&mut self) {
        self.state.reset();
        self.vote_verifier.clear();
        self.timeout_manager.reset();
    }
}

impl Default for ConsensusEngine {
    fn default() -> Self {
        Self::new(ConsensusEngineConfig::default())
    }
}

// =============================================================================
// Error Handling
// =============================================================================

/// Error types for consensus engine
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConsensusError {
    /// Invalid validator
    InvalidValidator,
    /// Insufficient quorum
    InsufficientQuorum,
    /// Timeout expired
    TimeoutExpired,
    /// Invalid block signature
    InvalidSignature,
    /// Maximum rounds reached
    MaxRoundsReached,
    /// View change failed
    ViewChangeFailed,
}

impl std::fmt::Display for ConsensusError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConsensusError::InvalidValidator => write!(f, "Invalid validator"),
            ConsensusError::InsufficientQuorum => write!(f, "Insufficient quorum"),
            ConsensusError::TimeoutExpired => write!(f, "Timeout expired"),
            ConsensusError::InvalidSignature => write!(f, "Invalid signature"),
            ConsensusError::MaxRoundsReached => write!(f, "Maximum rounds reached"),
            ConsensusError::ViewChangeFailed => write!(f, "View change failed"),
        }
    }
}

impl std::error::Error for ConsensusError {}
