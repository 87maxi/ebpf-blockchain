//! Consensus Engine - PoS 2/3 Tendermint-like
//!
//! Implementa un consenso de tipo Tendermint simplificado con:
//! - Máquina de estados: Propose → PreVote → PreCommit → Commit
//! - Quórum dinámico 2/3: (validators * 2 / 3) + 1
//! - Timeout handling para cada estado
//! - View change mechanism para rounds fallidos

use crate::config::types::block::{Block, BlockHeader, BlockSignature, SignatureType};
use crate::config::types::transaction::Transaction;
use libp2p::PeerId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::{Duration, Instant};
use tokio::sync::mpsc;
use tokio::time::Interval;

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

    /// Transición al siguiente estado principal
    pub fn next_main_state(&self) -> Option<ConsensusState> {
        match self {
            ConsensusState::Propose => Some(ConsensusState::PreVote),
            ConsensusState::PreVote => Some(ConsensusState::PreCommit),
            ConsensusState::PreCommit => Some(ConsensusState::Commit),
            ConsensusState::Commit => None, // Estado terminal
            ConsensusState::Timeout => Some(ConsensusState::ViewChange),
            ConsensusState::ViewChange => Some(ConsensusState::Propose),
        }
    }

    /// Verificar si el estado permite votación
    pub fn accepts_votes(&self) -> bool {
        matches!(self, ConsensusState::PreVote | ConsensusState::PreCommit)
    }
}

// =============================================================================
// Estructuras de Datos para Consenso
// =============================================================================

/// Información de round de consenso
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundInfo {
    /// Altura del bloque siendo procesado
    pub height: u64,
    /// Round actual (0, 1, 2, ...)
    pub round: u64,
    /// Proposer del round actual
    pub proposer: PeerId,
    /// Bloque propuesto (si existe)
    pub proposed_block: Option<Block>,
    /// Votos PreVote registrados
    pub prevote_votes: HashMap<PeerId, Vec<u8>>,
    /// Votos PreCommit registrados
    pub precommit_votes: HashMap<PeerId, Vec<u8>>,
}

impl RoundInfo {
    /// Crear nuevo RoundInfo
    pub fn new(height: u64, round: u64, proposer: PeerId) -> Self {
        Self {
            height,
            round,
            proposer,
            proposed_block: None,
            prevote_votes: HashMap::new(),
            precommit_votes: HashMap::new(),
        }
    }

    /// Añadir voto PreVote
    pub fn add_prevote(&mut self, validator: PeerId, vote: Vec<u8>) {
        self.prevote_votes.insert(validator, vote);
    }

    /// Añadir voto PreCommit
    pub fn add_precommit(&mut self, validator: PeerId, vote: Vec<u8>) {
        self.precommit_votes.insert(validator, vote);
    }

    /// Contar votos PreVote
    pub fn prevote_count(&self) -> usize {
        self.prevote_votes.len()
    }

    /// Contar votos PreCommit
    pub fn precommit_count(&self) -> usize {
        self.precommit_votes.len()
    }

    /// Verificar si tiene el quórum de PreVote
    pub fn has_prevote_quorum(&self, quorum_threshold: usize) -> bool {
        self.prevote_count() >= quorum_threshold
    }

    /// Verificar si tiene el quórum de PreCommit
    pub fn has_precommit_quorum(&self, quorum_threshold: usize) -> bool {
        self.precommit_count() >= quorum_threshold
    }
}

/// Evento del consenso
#[derive(Debug, Clone)]
pub enum ConsensusEvent {
    /// Bloque propuesto para consenso
    NewBlock(Block),
    /// Voto PreVote recibido
    Prevote {
        validator: PeerId,
        height: u64,
        round: u64,
        vote: Vec<u8>,
    },
    /// Voto PreCommit recibido
    PreCommit {
        validator: PeerId,
        height: u64,
        round: u64,
        vote: Vec<u8>,
    },
    /// Timeout en estado actual
    Timeout(ConsensusState),
    /// Bloque comprometido y listo para commit
    BlockCommitted(Block),
    /// Error en consenso
    Error(String),
}

// =============================================================================
// Máquina de Estados de Consenso PoS 2/3
// =============================================================================

/// Consensus Engine - Máquina de estados PoS 2/3 (Tendermint-like)
pub struct ConsensusEngine {
    /// Validadores en la red
    validators: Vec<PeerId>,
    /// ID del nodo actual
    node_id: PeerId,
    /// Estado actual de la máquina
    state: ConsensusState,
    /// Altura actual
    height: u64,
    /// Round actual
    round: u64,
    /// Threshold de quórum (2/3 + 1)
    quorum_threshold: usize,
    /// Timeout actual (interval)
    timeout_interval: Option<Interval>,
    /// Channel para eventos
    event_tx: Option<mpsc::Sender<ConsensusEvent>>,
    /// Información del round actual
    current_round: Option<RoundInfo>,
    /// Bloques comprometidos (lista de hashes confirmados)
    committed_blocks: Vec<[u8; 32]>,
}

impl ConsensusEngine {
    /// Crear nuevo ConsensusEngine
    pub fn new(
        validators: Vec<PeerId>,
        node_id: PeerId,
        initial_height: u64,
    ) -> Self {
        let quorum = calculate_quorum(validators.len());

        Self {
            validators,
            node_id,
            state: ConsensusState::Propose,
            height: initial_height,
            round: 0,
            quorum_threshold: quorum,
            timeout_interval: None,
            event_tx: None,
            current_round: None,
            committed_blocks: vec![],
        }
    }

    /// Configurar channel de eventos
    pub fn with_event_channel(mut self, tx: mpsc::Sender<ConsensusEvent>) -> Self {
        self.event_tx = Some(tx);
        self
    }

    /// Configurar timeout interval
    pub fn with_timeout(mut self, duration: Duration) -> Self {
        self.timeout_interval = Some(tokio::time::interval(duration));
        self
    }

    /// Calcular quórum (2/3 + 1)
    pub fn quorum_threshold(&self) -> usize {
        self.quorum_threshold
    }

    /// Total de validadores
    pub fn total_validators(&self) -> usize {
        self.validators.len()
    }

    /// Obtener estado actual
    pub fn state(&self) -> ConsensusState {
        self.state
    }

    /// Obtener altura actual
    pub fn height(&self) -> u64 {
        self.height
    }

    /// Obtener round actual
    pub fn round(&self) -> u64 {
        self.round
    }

    /// Incrementar altura
    pub fn increment_height(&mut self) {
        self.height += 1;
        self.round = 0; // Reset round al nuevo height
    }

    /// Incrementar round
    pub fn increment_round(&mut self) {
        self.round += 1;
    }

    /// Determinar proposer para un round
    pub fn get_proposer_for_round(&self, height: u64, round: u64) -> PeerId {
        // Simplificado: usar modulo para elegir proposer
        let index = ((height + round) as usize) % self.validators.len();
        self.validators[index]
    }

    /// Verificar si este nodo es el proposer actual
    pub fn is_proposer(&self) -> bool {
        let proposer = self.get_proposer_for_round(self.height, self.round);
        proposer == self.node_id
    }

    /// Start de propuestas (solo si este nodo es proposer)
    pub fn start_proposal(&mut self, block: Block) {
        if !self.is_proposer() {
            tracing::warn!("Not proposer, cannot start proposal");
            return;
        }

        // Crear nuevo round
        self.current_round = Some(RoundInfo::new(
            self.height,
            self.round,
            self.node_id,
        ));

        // Añadir bloque propuesto
        self.current_round.as_mut().unwrap().proposed_block = Some(block);

        // Cambiar a estado PreVote
        self.state = ConsensusState::PreVote;

        tracing::info!(
            "Started proposal at height={}, round={}",
            self.height,
            self.round
        );

        // Enviar evento
        if let Some(ref tx) = self.event_tx {
            let _ = tx.try_send(ConsensusEvent::NewBlock(
                self.current_round.as_ref().unwrap().proposed_block.clone().unwrap(),
            ));
        }
    }

    /// Recibir voto PreVote
    pub fn receive_prevote(&mut self, validator: PeerId, vote: Vec<u8>) {
        if self.state != ConsensusState::PreVote {
            tracing::warn!(
                "Received prevote in wrong state: {:?}",
                self.state
            );
            return;
        }

        // Agregar voto
        if let Some(ref mut round) = self.current_round {
            round.add_prevote(validator, vote);

            // Verificar quórum
            if round.has_prevote_quorum(self.quorum_threshold) {
                tracing::info!("Prevote quorum reached at height={}, round={}", self.height, self.round);
                
                // Mover a PreCommit
                self.state = ConsensusState::PreCommit;
                
                // Enviar evento
                if let Some(ref tx) = self.event_tx {
                    let _ = tx.try_send(ConsensusEvent::Prevote {
                        validator,
                        height: self.height,
                        round: self.round,
                        vote,
                    });
                }
            }
        }
    }

    /// Recibir voto PreCommit
    pub fn receive_precommit(&mut self, validator: PeerId, vote: Vec<u8>) {
        if self.state != ConsensusState::PreCommit {
            tracing::warn!(
                "Received precommit in wrong state: {:?}",
                self.state
            );
            return;
        }

        // Agregar voto
        if let Some(ref mut round) = self.current_round {
            round.add_precommit(validator, vote);

            // Verificar quórum de PreCommit
            if round.has_precommit_quorum(self.quorum_threshold) {
                tracing::info!("PreCommit quorum reached at height={}, round={}", self.height, self.round);
                
                // Commit the block
                self.state = ConsensusState::Commit;
                
                // Añadir a committed_blocks
                if let Some(ref block) = self.current_round.as_ref().unwrap().proposed_block {
                    let block_hash = block.compute_block_hash();
                    self.committed_blocks.push(block_hash);
                }

                // Enviar evento
                if let Some(ref tx) = self.event_tx {
                    if let Some(ref block) = self.current_round.as_ref().unwrap().proposed_block {
                        let _ = tx.try_send(ConsensusEvent::BlockCommitted(block.clone()));
                    }
                }

                // Incrementar altura para el siguiente bloque
                self.increment_height();
                
                // Resetear a Propose para el nuevo bloque
                self.state = ConsensusState::Propose;
            }
        }
    }

    /// Manejar timeout en estado actual
    pub fn handle_timeout(&mut self) {
        tracing::warn!("Timeout in state: {:?}", self.state);

        match self.state {
            ConsensusState::Propose => {
                // Timeout en propose, pasar a PreVote
                self.state = ConsensusState::PreVote;
            }
            ConsensusState::PreVote => {
                // Timeout en prevote, intentar avanzar
                if let Some(ref round) = self.current_round {
                    if round.prevote_count() > 0 {
                        // Al menos algunos votos, avanzar a PreCommit
                        self.state = ConsensusState::PreCommit;
                    } else {
                        // Sin votos, cambiar view
                        self.state = ConsensusState::ViewChange;
                    }
                } else {
                    self.state = ConsensusState::ViewChange;
                }
            }
            ConsensusState::PreCommit => {
                // Timeout en precommit, intentar avanzar o view change
                if let Some(ref round) = self.current_round {
                    if round.precommit_count() > 0 {
                        // Al menos algunos votos, intentar commit
                        self.state = ConsensusState::Commit;
                    } else {
                        self.state = ConsensusState::ViewChange;
                    }
                } else {
                    self.state = ConsensusState::ViewChange;
                }
            }
            ConsensusState::Commit => {
                // Commit timeout, ir a siguiente propuesta
                self.state = ConsensusState::Propose;
            }
            ConsensusState::Timeout | ConsensusState::ViewChange => {
                // Ya en view change, intentar propose
                self.state = ConsensusState::Propose;
                self.increment_round();
            }
        }

        // Enviar evento de timeout
        if let Some(ref tx) = self.event_tx {
            let _ = tx.try_send(ConsensusEvent::Timeout(self.state));
        }
    }

    /// Manejar ViewChange (cuando un round falla completamente)
    pub fn view_change(&mut self) {
        tracing::info!(
            "View change at height={}, round {}",
            self.height,
            self.round
        );

        // Incrementar round
        self.increment_round();

        // Resetear round info
        self.current_round = None;

        // Verificar si es proposer para el nuevo round
        if self.is_proposer() {
            self.state = ConsensusState::Propose;
        } else {
            self.state = ConsensusState::PreVote; // Saltar a prevote si no es proposer
        }
    }

    /// Run loop del consenso (async)
    pub async fn run(&mut self) {
        loop {
            // Manejar timeout del interval
            if let Some(ref mut interval) = self.timeout_interval {
                interval.tick().await;
                self.handle_timeout();
            }

            // Procesar según estado actual
            match self.state {
                ConsensusState::Propose => {
                    // Esperar bloque para proponer (en producción, desde la API)
                    // Por ahora, solo avanzar si es proposer
                    if self.is_proposer() {
                        tracing::info!(
                            "Node {} is proposer at height={}, round={}",
                            self.node_id,
                            self.height,
                            self.round
                        );
                        // Aquí se recibiría el bloque desde otra fuente
                    }
                }
                ConsensusState::PreVote => {
                    // Escuchar votos PreVote
                    tracing::debug!("Waiting for prevotes at height={}, round={}", self.height, self.round);
                }
                ConsensusState::PreCommit => {
                    // Escuchar votos PreCommit
                    tracing::debug!("Waiting for precommits at height={}, round={}", self.height, self.round);
                }
                ConsensusState::Commit => {
                    // Bloque committeado, listo para siguiente
                    tracing::info!(
                        "Block committed at height={}",
                        self.height
                    );
                    
                    // El increment_height ya se hizo en receive_precommit
                }
                ConsensusState::Timeout | ConsensusState::ViewChange => {
                    // View change logic
                    self.view_change();
                }
            }

            // Small delay to avoid busy loop
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

// =============================================================================
// Funciones Auxiliares
// =============================================================================

/// Calcular quórum (2/3 + 1)
///
/// Para N validadores, se requiere (N * 2 / 3) + 1 votos para alcanzar quórum
/// Esto garantiza tolerancia a fallos bizantinos (puede haber hasta 1/3 de maliciosos)
///
/// # Examples
/// ```
/// assert_eq!(calculate_quorum(3), 3);  // 3 * 2/3 + 1 = 3
/// assert_eq!(calculate_quorum(5), 4);  // 5 * 2/3 + 1 = 4
/// assert_eq!(calculate_quorum(10), 7); // 10 * 2/3 + 1 = 7
/// ```
pub fn calculate_quorum(validators: usize) -> usize {
    (validators * 2 / 3) + 1
}

// =============================================================================
// Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use libp2p::identity::Keypair;

    fn generate_peer_id() -> PeerId {
        let keypair = Keypair::generate_ed25519();
        PeerId::from_public_key(&keypair.public())
    }

    #[test]
    fn test_quorum_calculates_correctly() {
        assert_eq!(calculate_quorum(3), 3);
        assert_eq!(calculate_quorum(5), 4);
        assert_eq!(calculate_quorum(10), 7);
        assert_eq!(calculate_quorum(100), 67);
    }

    #[test]
    fn test_consensus_engine_creation() {
        let validators = vec![
            generate_peer_id(),
            generate_peer_id(),
            generate_peer_id(),
        ];
        let node_id = validators[0];

        let engine = ConsensusEngine::new(validators, node_id, 1);

        assert_eq!(engine.height(), 1);
        assert_eq!(engine.round(), 0);
        assert_eq!(engine.quorum_threshold(), 3);
        assert_eq!(engine.state(), ConsensusState::Propose);
    }

    #[test]
    fn test_consensus_state_transitions() {
        let validators = vec![
            generate_peer_id(),
            generate_peer_id(),
            generate_peer_id(),
        ];
        let node_id = validators[0];

        let mut engine = ConsensusEngine::new(validators, node_id, 1);

        // State debe empezar en Propose
        assert_eq!(engine.state(), ConsensusState::Propose);

        // Simular propuesta
        let block = Block::new(
            BlockHeader::new(
                1,
                1000000,
                node_id,
                [0u8; 32],
                [1u8; 32],
                [2u8; 32],
                [3u8; 32],
                3,
            ),
            vec![],
        );
        engine.start_proposal(block);

        // Debería avanzar a PreVote
        assert_eq!(engine.state(), ConsensusState::PreVote);

        // Agregar votos PreVote suficientes
        for i in 0..3 {
            engine.receive_prevote(
                validators[i],
                vec![1], // Voto affirmative
            );
        }

        // Debería avanzar a PreCommit
        assert_eq!(engine.state(), ConsensusState::PreCommit);

        // Agregar votos PreCommit suficientes
        for i in 0..3 {
            engine.receive_precommit(
                validators[i],
                vec![1], // Voto affirmative
            );
        }

        // Debería commit y avanzar
        assert_eq!(engine.state(), ConsensusState::Propose);
        assert_eq!(engine.height(), 2);
    }

    #[test]
    fn test_timeout_handling() {
        let validators = vec![
            generate_peer_id(),
            generate_peer_id(),
            generate_peer_id(),
        ];
        let node_id = validators[0];

        let mut engine = ConsensusEngine::new(validators, node_id, 1);

        // Empezar propuesta
        let block = Block::new(
            BlockHeader::new(
                1,
                1000000,
                node_id,
                [0u8; 32],
                [1u8; 32],
                [2u8; 32],
                [3u8; 32],
                3,
            ),
            vec![],
        );
        engine.start_proposal(block);
        assert_eq!(engine.state(), ConsensusState::PreVote);

        // Simular timeout
        engine.handle_timeout();

        // Debería permanecer en PreVote (tiene tiempo para votar)
        // o avanzar dependiendo de implementación
        assert!(matches!(
            engine.state(),
            ConsensusState::PreVote | ConsensusState::PreCommit
        ));
    }

    #[test]
    fn test_is_proposer() {
        let validators = vec![
            generate_peer_id(),
            generate_peer_id(),
            generate_peer_id(),
            generate_peer_id(),
        ];
        let node_ids: Vec<PeerId> = validators.clone();

        // Cada nodo debería ser proposer para algunos rounds
        for (i, node_id) in node_ids.iter().enumerate() {
            let mut engine = ConsensusEngine::new(validators.clone(), *node_id, 1);
            
            // Para height=1, round=i, cada nodo debería ser proposer
            // (simplificado, en realidad es más complejo)
            engine.round = i as u64;
            
            // Al menos uno debería ser proposer
            if (1 + i as u64) % validators.len() as u64 == 0 {
                assert!(engine.is_proposer());
            }
        }
    }

    #[test]
    fn test_round_info() {
        let proposer = generate_peer_id();
        let mut round = RoundInfo::new(1, 0, proposer);

        assert_eq!(round.height, 1);
        assert_eq!(round.round, 0);
        assert_eq!(round.prevote_count(), 0);
        assert_eq!(round.precommit_count(), 0);

        // Agregar votos
        let validator1 = generate_peer_id();
        let validator2 = generate_peer_id();

        round.add_prevote(validator1, vec![1]);
        round.add_prevote(validator2, vec![1]);

        assert_eq!(round.prevote_count(), 2);
        assert!(!round.has_prevote_quorum(3));
        assert!(round.has_prevote_quorum(2));

        // Agregar PreCommit
        round.add_precommit(validator1, vec![1]);

        assert_eq!(round.precommit_count(), 1);
    }

    #[test]
    fn test_state_machine_validity() {
        // Verificar transiciones válidas
        assert_eq!(ConsensusState::Propose.next_main_state(), Some(ConsensusState::PreVote));
        assert_eq!(ConsensusState::PreVote.next_main_state(), Some(ConsensusState::PreCommit));
        assert_eq!(ConsensusState::PreCommit.next_main_state(), Some(ConsensusState::Commit));
        assert_eq!(ConsensusState::Commit.next_main_state(), None); // Terminal
        assert_eq!(ConsensusState::Timeout.next_main_state(), Some(ConsensusState::ViewChange));
        assert_eq!(ConsensusState::ViewChange.next_main_state(), Some(ConsensusState::Propose));

        // Verificar estados que aceptan votos
        assert!(ConsensusState::PreVote.accepts_votes());
        assert!(ConsensusState::PreCommit.accepts_votes());
        assert!(!ConsensusState::Propose.accepts_votes());
        assert!(!ConsensusState::Commit.accepts_votes());
    }
}
