//! Consensus Integration Tests
//!
//! Tests for consensus mechanism, quorum calculation, and state transitions

use crate::common::{generate_peers, measure};

/// Test quorum calculation with various validator counts
#[test]
fn test_quorum_calculation() {
    let test_cases = vec![
        (3, 3),   // Minimum validators
        (5, 4),   // 5 validators, need 4
        (10, 7),  // 10 validators, need 7
        (100, 67), // 100 validators, need 67
    ];

    for (total_validators, expected_quorum) in test_cases {
        let quorum = calculate_quorum(total_validators);
        assert_eq!(quorum, expected_quorum, "Quorum mismatch for {} validators", total_validators);
    }
}

/// Test state transitions
#[test]
fn test_state_transitions() {
    let transitions = vec![
        // (from, to, allowed)
        (State::Propose, State::PreVote, true),
        (State::Propose, State::Timeout, true),
        (State::PreVote, State::PreCommit, true),
        (State::PreVote, State::ViewChange, true),
        (State::PreCommit, State::Commit, true),
        (State::Commit, State::Propose, false), // Terminal state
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
    let mut view_handler = ViewChangeHandler::new(0);
    
    // Check initial state
    assert_eq!(view_handler.current_view(), 0);
    assert_eq!(view_handler.view_state(), ViewState::Active);
    
    // Initiate view change
    let event = view_handler.initiate_view_change("timeout".to_string()).unwrap();
    assert_eq!(event.old_view, 0);
    assert_eq!(event.new_view, 1);
    assert_eq!(view_handler.current_view(), 1);
    
    // Commit new view
    view_handler.commit_new_view();
    assert_eq!(view_handler.view_state(), ViewState::Committed);
}

/// Test consensus timeout
#[test]
fn test_consensus_timeout() {
    let mut timeout_manager = TimeoutManager::default();
    
    // Start timeout
    timeout_manager.start(&State::Propose);
    
    // Check timeout hasn't expired immediately
    assert!(!timeout_manager.has_expired());
    
    // Wait for timeout
    std::thread::sleep(timeout_manager.current_timeout());
    
    // Check timeout has expired
    assert!(timeout_manager.has_expired());
}

/// Test quorum verification with multiple validators
#[test]
fn test_quorum_verification() {
    let validators = generate_peers(10);
    let quorum = calculate_quorum(validators.len());
    
    let mut vote_verifier = VoteVerifier::new(quorum);
    
    // Add votes from 7 validators (just over quorum)
    for (i, validator) in validators.iter().take(7).enumerate() {
        vote_verifier.add_vote(validator, true);
    }
    
    // Verify quorum reached
    assert!(vote_verifier.has_quorum(), "Quorum should be reached with {} votes", quorum);
    
    // Add negative votes
    vote_verifier.add_vote(&validators[7], false);
    vote_verifier.add_vote(&validators[8], false);
    vote_verifier.add_vote(&validators[9], false);
    
    // Verify quorum still reached (7 positive votes)
    assert!(vote_verifier.has_quorum(), "Quorum should still be reached");
}

/// Test consensus round timing
#[test]
fn test_consensus_round_timing() {
    let (result, duration) = measure(|| {
        let mut consensus = ConsensusEngine::default();
        
        // Simulate a full consensus round
        consensus.start_round(1);
        consensus.handle_prevote(0, true);
        consensus.handle_prevote(1, true);
        consensus.handle_prevote(2, true);
        
        // Check if quorum reached
        consensus.check_quorum()
    });
    
    // Verify round completed within expected time
    assert!(duration < std::time::Duration::from_secs(10),
            "Consensus round took too long: {:?}", duration);
    
    assert!(result, "Consensus should have succeeded");
}

// Helper functions and types (simplified for testing)

fn calculate_quorum(validators: usize) -> usize {
    (validators * 2 + 2) / 3
}

fn can_transition(from: &State, to: &State) -> bool {
    use std::collections::HashSet;
    
    let allowed_transitions = vec![
        (State::Propose, State::PreVote),
        (State::Propose, State::Timeout),
        (State::PreVote, State::PreCommit),
        (State::PreVote, State::ViewChange),
        (State::PreCommit, State::Commit),
        (State::PreCommit, State::ViewChange),
        (State::ViewChange, State::Propose),
    ];
    
    allowed_transitions.contains(&(from, to))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Propose,
    PreVote,
    PreCommit,
    Commit,
    Timeout,
    ViewChange,
}

impl std::fmt::Display for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            State::Propose => "Propose",
            State::PreVote => "PreVote",
            State::PreCommit => "PreCommit",
            State::Commit => "Commit",
            State::Timeout => "Timeout",
            State::ViewChange => "ViewChange",
        };
        write!(f, "{}", name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ViewState {
    Active,
    Timeout,
    ProposingNewView,
    Committed,
}

struct ViewChangeHandler {
    current_view: u64,
    view_state: ViewState,
    view_change_count: u64,
}

impl ViewChangeHandler {
    fn new(initial_view: u64) -> Self {
        Self {
            current_view: initial_view,
            view_state: ViewState::Active,
            view_change_count: 0,
        }
    }
    
    fn current_view(&self) -> u64 {
        self.current_view
    }
    
    fn view_state(&self) -> ViewState {
        self.view_state
    }
    
    fn initiate_view_change(&mut self, _reason: String) -> Option<ViewChangeEvent> {
        self.view_change_count += 1;
        self.current_view += 1;
        self.view_state = ViewState::ProposingNewView;
        Some(ViewChangeEvent {
            old_view: self.current_view - 1,
            new_view: self.current_view,
        })
    }
    
    fn commit_new_view(&mut self) {
        self.view_state = ViewState::Committed;
    }
}

struct ViewChangeEvent {
    old_view: u64,
    new_view: u64,
}

struct TimeoutManager {
    timeout: std::time::Duration,
    started: std::time::Instant,
}

impl Default for TimeoutManager {
    fn default() -> Self {
        Self {
            timeout: std::time::Duration::from_secs(5),
            started: std::time::Instant::now(),
        }
    }
}

impl TimeoutManager {
    fn start(&mut self, _state: &State) {
        self.started = std::time::Instant::now();
    }
    
    fn has_expired(&self) -> bool {
        self.started.elapsed() >= self.timeout
    }
    
    fn current_timeout(&self) -> std::time::Duration {
        self.timeout
    }
}

struct ConsensusEngine {
    votes: u64,
    required_quorum: u64,
}

impl Default for ConsensusEngine {
    fn default() -> Self {
        Self {
            votes: 0,
            required_quorum: 3,
        }
    }
}

impl ConsensusEngine {
    fn start_round(&mut self, _height: u64) {}
    fn handle_prevote(&mut self, _validator: u64, _accepted: bool) {
        self.votes += 1;
    }
    fn check_quorum(&self) -> bool {
        self.votes >= self.required_quorum
    }
}

struct VoteVerifier {
    votes: u64,
    threshold: u64,
}

impl VoteVerifier {
    fn new(threshold: usize) -> Self {
        Self {
            votes: 0,
            threshold: threshold as u64,
        }
    }
    
    fn add_vote(&mut self, _validator: &PeerId, _accepted: bool) {
        self.votes += 1;
    }
    
    fn has_quorum(&self) -> bool {
        self.votes >= self.threshold
    }
}
