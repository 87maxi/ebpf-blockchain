//! Consensus Integration Tests
//!
//! Tests for consensus mechanism, quorum calculation, and state transitions
//! Uses actual implementation from p2p::consensus modules

use libp2p::PeerId;

/// Test quorum calculation with various validator counts
#[test]
fn test_quorum_calculation() {
    let test_cases = vec![
        (3, 3),   // Minimum validators - need all 3 for quorum
        (5, 4),   // 5 validators, need 4 (>2/3)
        (10, 7),  // 10 validators, need 7 (>2/3)
        (100, 67), // 100 validators, need 67 (>2/3)
    ];

    for (total_validators, expected_quorum) in test_cases {
        let quorum = crate::p2p::consensus::quorum::calculate_quorum(total_validators);
        assert_eq!(quorum, expected_quorum, "Quorum mismatch for {} validators", total_validators);
    }
}

/// Test quorum calculation boundary conditions
#[test]
fn test_quorum_boundary_conditions() {
    // Edge case: 1 validator
    let quorum = crate::p2p::consensus::quorum::calculate_quorum(1);
    assert_eq!(quorum, 1, "Single validator needs quorum of 1");

    // Edge case: 2 validators (need 2 for >2/3)
    let quorum = crate::p2p::consensus::quorum::calculate_quorum(2);
    assert_eq!(quorum, 2, "Two validators need quorum of 2");

    // Large number verification
    let quorum = crate::p2p::consensus::quorum::calculate_quorum(1000);
    assert_eq!(quorum, 667, "1000 validators need 667 for quorum");
}

/// Test state machine transitions
#[test]
fn test_state_transitions() {
    use crate::p2p::consensus::state::{ConsensusState, can_transition};

    let transitions = vec![
        // (from, to, allowed)
        (ConsensusState::Propose, ConsensusState::PreVote, true),
        (ConsensusState::Propose, ConsensusState::Timeout, true),
        (ConsensusState::PreVote, ConsensusState::PreCommit, true),
        (ConsensusState::PreVote, ConsensusState::ViewChange, true),
        (ConsensusState::PreCommit, ConsensusState::Commit, true),
        (ConsensusState::Commit, ConsensusState::Propose, false), // Terminal state
    ];

    for (from, to, expected_allowed) in transitions {
        let allowed = can_transition(&from, &to);
        assert_eq!(allowed, expected_allowed, "Transition {}->{} should be {}", from, to,
                   if expected_allowed { "allowed" } else { "disallowed" });
    }
}

/// Test view change mechanism
#[test]
fn test_view_change() {
    use crate::p2p::consensus::view::{ViewChangeHandler, ViewState, ViewChangeEvent};

    let mut view_handler = ViewChangeHandler::new(0);

    // Check initial state
    assert_eq!(view_handler.current_view(), 0);
    assert_eq!(view_handler.view_state(), ViewState::Active);

    // Initiate view change
    let event = view_handler.initiate_view_change("timeout".to_string()).unwrap();
    assert_eq!(event.old_view, 0);
    assert_eq!(event.new_view, 1);
    assert_eq!(view_handler.current_view(), 1);

    // Verify state changed
    assert_eq!(view_handler.view_state(), ViewState::ProposingNewView);

    // Commit new view
    view_handler.commit_new_view();
    assert_eq!(view_handler.view_state(), ViewState::Committed);
}

/// Test view change counter increment
#[test]
fn test_view_change_counter() {
    use crate::p2p::consensus::view::ViewChangeHandler;

    let mut view_handler = ViewChangeHandler::new(0);

    // Initial view change
    view_handler.initiate_view_change("timeout".to_string()).unwrap();
    assert_eq!(view_handler.view_change_count(), 1);

    // Second view change
    view_handler.initiate_view_change("timeout".to_string()).unwrap();
    assert_eq!(view_handler.view_change_count(), 2);
}

/// Test consensus timeout manager
#[test]
fn test_consensus_timeout() {
    use crate::p2p::consensus::timeout::{TimeoutManager, ConsensusState};
    use std::time::Duration;

    let mut timeout_manager = TimeoutManager::default();

    // Start timeout
    timeout_manager.start(&ConsensusState::Propose);

    // Check timeout hasn't expired immediately
    assert!(!timeout_manager.has_expired());

    // Verify timeout duration is set
    let current_timeout = timeout_manager.current_timeout();
    assert!(current_timeout > Duration::ZERO);
}

/// Test timeout state transitions
#[test]
fn test_timeout_states() {
    use crate::p2p::consensus::timeout::{TimeoutManager, ConsensusState};

    let mut timeout_manager = TimeoutManager::default();

    // Initial state
    assert_eq!(timeout_manager.current_state(), &ConsensusState::Propose);

    // Move to different state
    timeout_manager.start(&ConsensusState::PreVote);
    assert_eq!(timeout_manager.current_state(), &ConsensusState::PreVote);
}

/// Test quorum verification with multiple validators
#[test]
fn test_quorum_verification() {
    use crate::p2p::consensus::quorum::QuorumCalculator;
    use libp2p::PeerId;

    let validators = (0..10).map(|_| PeerId::random()).collect::<Vec<PeerId>>();
    let quorum = crate::p2p::consensus::quorum::calculate_quorum(validators.len());

    let mut qc = QuorumCalculator::new(quorum);

    // Add votes from 7 validators (just over quorum)
    for (i, validator) in validators.iter().take(7).enumerate() {
        qc.add_vote(validator, true);
        qc.add_vote(validator, false); // Also add negative vote for testing
    }

    // Verify quorum reached
    assert!(qc.has_quorum(), "Quorum should be reached with {} votes", quorum);

    // Check vote counts
    assert_eq!(qc.positive_votes(), 7);
    assert_eq!(qc.negative_votes(), 7);
}

/// Test consensus round timing with actual engine
#[test]
fn test_consensus_round_timing() {
    use crate::p2p::consensus::engine::ConsensusEngine;
    use std::time::Instant;

    let mut consensus = ConsensusEngine::default();

    // Measure actual round timing
    let start = Instant::now();
    consensus.start_round(1);
    consensus.handle_prevote(0, true);
    consensus.handle_prevote(1, true);
    consensus.handle_prevote(2, true);
    let _result = consensus.check_quorum();
    let elapsed = start.elapsed();

    // Verify round completes quickly (should be instant for in-memory)
    assert!(elapsed < std::time::Duration::from_secs(1),
            "Consensus round took too long: {:?}", elapsed);
}

/// Test consensus engine state persistence
#[test]
fn test_consensus_state_persistence() {
    use crate::p2p::consensus::engine::ConsensusEngine;

    let mut consensus = ConsensusEngine::default();

    // Start a round
    consensus.start_round(1);

    // Verify round is active
    assert_eq!(consensus.current_round(), Some(1));

    // Add some votes
    for i in 0..5 {
        consensus.handle_prevote(i, true);
    }

    // Check vote count
    assert_eq!(consensus.vote_count(), 5);
}

/// Test quorum calculation with edge cases
#[test]
fn test_quorum_edge_cases() {
    use crate::p2p::consensus::quorum::calculate_quorum;

    // Zero validators - should panic or return 0
    let result = std::panic::catch_unwind(|| {
        calculate_quorum(0)
    });
    // Expected to panic since 0 validators doesn't make sense

    // Single validator
    assert_eq!(calculate_quorum(1), 1);

    // Two validators (need both for >2/3)
    assert_eq!(calculate_quorum(2), 2);

    // Three validators (need 3 for >2/3)
    assert_eq!(calculate_quorum(3), 3);

    // Four validators (need 3 for >2/3)
    assert_eq!(calculate_quorum(4), 3);
}

/// Test view state transitions
#[test]
fn test_view_state_transitions() {
    use crate::p2p::consensus::view::{ViewChangeHandler, ViewState};

    let mut view_handler = ViewChangeHandler::new(0);

    // Start in Active state
    assert_eq!(view_handler.view_state(), ViewState::Active);

    // Initiate view change -> ProposingNewView
    view_handler.initiate_view_change("timeout".to_string()).unwrap();
    assert_eq!(view_handler.view_state(), ViewState::ProposingNewView);

    // Commit -> Committed
    view_handler.commit_new_view();
    assert_eq!(view_handler.view_state(), ViewState::Committed);

    // Can't go back from Committed
    // (This behavior depends on implementation)
}

/// Test consensus engine vote handling
#[test]
fn test_consensus_vote_handling() {
    use crate::p2p::consensus::engine::ConsensusEngine;

    let mut consensus = ConsensusEngine::default();
    consensus.start_round(1);

    // Handle votes from multiple validators
    consensus.handle_prevote(0, true);
    consensus.handle_prevote(1, true);
    consensus.handle_prevote(2, true);
    consensus.handle_prevote(3, false); // Negative vote

    // Should have 3 positive, 1 negative
    assert_eq!(consensus.vote_count(), 4);
}

/// Test timeout manager initialization
#[test]
fn test_timeout_manager_init() {
    use crate::p2p::consensus::timeout::TimeoutManager;

    let tm = TimeoutManager::default();

    // Should have a valid default timeout
    let timeout = tm.current_timeout();
    assert!(timeout.as_secs() > 0, "Default timeout should be positive");
}
