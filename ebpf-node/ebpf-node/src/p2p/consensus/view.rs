//! View Change Mechanism - Handle view changes for failed consensus rounds
//!
//! Manages view changes when consensus rounds fail due to timeout or insufficient votes

use serde::{Deserialize, Serialize};
use std::time::Instant;

// =============================================================================
// Estado de View Change
// =============================================================================

/// Estado de la vista actual
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ViewState {
    /// Vista normal, consenso activo
    Active,
    /// Vista caducada, iniciando cambio
    Timeout,
    /// Vista nueva siendo propuesta
    ProposingNewView,
    /// Nueva vista confirmada
    Committed,
}

/// Evento de cambio de vista
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ViewChangeEvent {
    /// View anterior
    pub old_view: u64,
    /// Nueva view
    pub new_view: u64,
    /// Timestamp del evento
    pub timestamp: Instant,
    /// Razón del cambio
    pub reason: String,
    /// Altura del bloque
    pub height: u64,
}

impl ViewChangeEvent {
    /// Create new view change event
    pub fn new(old_view: u64, new_view: u64, reason: String, height: u64) -> Self {
        Self {
            old_view,
            new_view,
            timestamp: Instant::now(),
            reason,
            height,
        }
    }
}

// =============================================================================
// Handler de Cambio de Vista
// =============================================================================

/// Handler para cambios de vista
#[derive(Debug, Clone)]
pub struct ViewChangeHandler {
    current_view: u64,
    view_state: ViewState,
    view_start_time: Instant,
    max_view_changes: u64,
    view_change_count: u64,
}

impl ViewChangeHandler {
    /// Create new view change handler
    pub fn new(initial_view: u64) -> Self {
        Self {
            current_view: initial_view,
            view_state: ViewState::Active,
            view_start_time: Instant::now(),
            max_view_changes: 10, // Maximum view changes before giving up
            view_change_count: 0,
        }
    }

    /// Get current view
    pub fn current_view(&self) -> u64 {
        self.current_view
    }

    /// Get view state
    pub fn view_state(&self) -> ViewState {
        self.view_state
    }

    /// Check if view change is needed
    pub fn needs_view_change(&self, timeout_duration: std::time::Duration) -> bool {
        if self.view_state != ViewState::Active {
            return false;
        }

        let elapsed = Instant::now().duration_since(self.view_start_time);
        elapsed >= timeout_duration
    }

    /// Initiate view change
    pub fn initiate_view_change(&mut self, reason: String, height: u64) -> Option<ViewChangeEvent> {
        if self.view_change_count >= self.max_view_changes {
            // Too many view changes, consider giving up
            return None;
        }

        self.view_change_count += 1;
        self.view_state = ViewState::ProposingNewView;
        self.current_view += 1;

        Some(ViewChangeEvent::new(
            self.current_view - 1,
            self.current_view,
            reason,
            height,
        ))
    }

    /// Confirm new view
    pub fn commit_new_view(&mut self) {
        self.view_state = ViewState::Committed;
        self.view_start_time = Instant::now();
    }

    /// Reset to active state
    pub fn reset_active(&mut self) {
        self.view_state = ViewState::Active;
        self.view_start_time = Instant::now();
    }

    /// Check if maximum view changes reached
    pub fn max_view_changes_reached(&self) -> bool {
        self.view_change_count >= self.max_view_changes
    }

    /// Get view change count
    pub fn view_change_count(&self) -> u64 {
        self.view_change_count
    }

    /// Get view start time
    pub fn view_start_time(&self) -> Instant {
        self.view_start_time
    }

    /// Calculate time in current view
    pub fn time_in_current_view(&self) -> std::time::Duration {
        Instant::now().duration_since(self.view_start_time)
    }
}

impl Default for ViewChangeHandler {
    fn default() -> Self {
        Self::new(0)
    }
}

// =============================================================================
// Proposal for New View
// =============================================================================

/// Propuesta de nueva vista
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewViewProposal {
    /// Nueva view number
    pub new_view: u64,
    /// Block proposal for new view
    pub proposal_hash: [u8; 32],
    /// Timeout para la vista actual
    pub last_timeout: Instant,
    /// Validators who requested view change
    pub view_change_votes: Vec<u64>, // validator IDs
    /// Height being proposed
    pub height: u64,
}

impl NewViewProposal {
    /// Create new view proposal
    pub fn new(new_view: u64, proposal_hash: [u8; 32], height: u64) -> Self {
        Self {
            new_view,
            proposal_hash,
            last_timeout: Instant::now(),
            view_change_votes: Vec::new(),
            height,
        }
    }

    /// Add view change vote
    pub fn add_view_change_vote(&mut self, validator_id: u64) {
        if !self.view_change_votes.contains(&validator_id) {
            self.view_change_votes.push(validator_id);
        }
    }

    /// Get view change count
    pub fn view_change_count(&self) -> usize {
        self.view_change_votes.len()
    }

    /// Verify quorum for view change
    pub fn has_view_change_quorum(&self, total_validators: u64) -> bool {
        // Need 2/3 + 1 validators to initiate view change
        let required = (total_validators as f64 * 2.0 / 3.0) as u64 + 1;
        self.view_change_votes.len() as u64 >= required
    }
}
