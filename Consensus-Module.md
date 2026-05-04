# Consensus Module

Consenso Proof of Stake con rotación de proponentes, quorum 2/3, firmas Ed25519 y mecanismo de slashing. Implementado en `config/node.rs` y `p2p/event_loop.rs`.

---

## Arquitectura del Consenso

```
┌──────────────────────────────────────────────────────────────────────┐
│                        CONSENSUS POSE                                 │
│                                                                       │
│  ┌────────────────────┐  ┌────────────────────┐  ┌────────────────┐  │
│  │ Proposer Rotation  │  │ Quorum Verification│  │ Slashing       │  │
│  │ ───────────────────│  │ ───────────────────│  │ Mechanism      │  │
│  │                    │  │                    │  │                │  │
│  │ height % validators│  │ (total * 2 + 2) / 3│  │ DOUBLE_VOTE    │  │
│  │ Round-robin        │  │ = ceil(2/3 * N)   │  │ OFFLINE        │  │
│  │ Deterministic      │  │ Supermajority      │  │ INVALID_BLOCK  │  │
│  │ No handshake       │  │ 3 validators: 2    │  │                │  │
│  │                    │  │ 5 validators: 4    │  │                │  │
│  │ validator_peers:   │  │ 7 validators: 5    │  │                │  │
│  │   Arc<Mutex<Vec>>  │  │                    │  │                │  │
│  │                    │  │ verify_vote():     │  │                │  │
│  │ proposer_rotation: │  │  1. Is validator?  │  │                │  │
│  │   Arc<Mutex<u64>>  │  │  2. Ed2v219 sig?  │  │                │  │
│  │                    │  │  3. No double-vote │  │                │  │
│  └────────────────────┘  └────────────────────┘  └────────────────┘  │
│                                                                       │
│  ┌──────────────────────────────────────────────────────────────┐    │
│  │                    Block Lifecycle                           │    │
│  │                                                              │    │
│  │  [Pending Txs] → [Proposer select] → [Create Block]         │    │
│  │       → [Sign Ed25519] → [Gossip Broadcast]                  │    │
│  │       → [Peers verify + vote] → [Collect 2/3 votes]          │    │
│  │       → [Block finalized] → [Append chain → RocksDB]         │    │
│  │       → [Checkpoint cada 100 blocks]                          │    │
│  └──────────────────────────────────────────────────────────────┘    │
│                                                                       │
│  ┌──────────────────────────────────────────────────────────────┐    │
│  │                    Consensus Timeout                         │    │
│  │                                                              │    │
│  │  CONSENSUS_ROUND_TIMEOUT_SECS = 30                           │    │
│  │  · Si no hay quorum en 30s → limpiar estado de votes        │    │
│  │  · Keys cleanup: votes:{tx_id}:*                             │    │
│  │  · Timeout marker: consensus_timeout:{tx_id}                 │    │
│  └──────────────────────────────────────────────────────────────┘    │
└──────────────────────────────────────────────────────────────────────┘
```

---

## Proposer Rotation

### Implementación (config/node.rs:175-188)

```rust
// Rotación round-robin determinística
pub fn get_next_proposer(&self) -> Option<String> {
    let mut idx = self.proposer_rotation_index.lock().unwrap();
    let validators = self.validator_peers.lock().unwrap();
    if validators.is_empty() {
        return None;
    }
    let proposer = validators[*idx as usize % validators.len()].clone();
    *idx += 1;
    Some(proposer)
}
```

### Ejemplo de Rotación (3 validators)

```
Height 0 → Validator 0  (idx=0, next idx=1)
Height 1 → Validator 1  (idx=1, next idx=2)
Height 2 → Validator 2  (idx=2, next idx=0)
Height 3 → Validator 0  (idx=0, next idx=1)
...
```

### Propiedades

| Propiedad | Descripción |
|---|---|
| **Determinismo** | Mismo proponente para todos los nodos a igual height |
| **Fairness** | Cada validador propone exactamente 1 de cada N bloques |
| **Sin comunicación** | No se requiere handshake para seleccionar proponente |
| **Resistencia** | Slashing protege contra validadores que no proponen |

---

## Generación de Bloques

### Implementación (config/node.rs:190-236)

```rust
pub fn create_block(&self, transactions: Vec<String>) -> anyhow::Result<Block> {
    // 1. Obtener altura actual + parent hash
    let latest_height: u64 = self.db.get(b"latest_height")...;
    let height = latest_height + 1;
    let parent_hash = self.get_parent_hash(latest_height)?;
    
    // 2. Seleccionar proponente (round-robin)
    let proposer = self.get_next_proposer().unwrap_or(self.local_peer_id.clone());
    
    // 3. Calcular hash SHA-256
    let mut hasher = sha2::Sha256::new();
    hasher.update(height.to_string().as_bytes());
    hasher.update(parent_hash.as_bytes());
    hasher.update(proposer.as_bytes());
    hasher.update(timestamp.to_string().as_bytes());
    for tx in &transactions {
        hasher.update(tx.as_bytes());
    }
    let hash = format!("0x{:x}", hasher.finalize());
    
    // 4. Crear y persistir bloque
    let block = Block { height, hash, parent_hash, proposer, timestamp, ... };
    self.db.put(format!("block:{}", height), bincode::serialize(&block)?)?;
    self.db.put(b"latest_height", bincode::serialize(&height)?)?;
    
    Ok(block)
}
```

### Estructura del Bloque

```rust
pub struct Block {
    pub height: u64,                      // 0 (genesis), 1, 2, ...
    pub hash: String,                     // "0x" + hex SHA-256
    pub parent_hash: String,              // "0x" + hex hash del padre
    pub proposer: String,                 // PeerId del proponente
    pub timestamp: u64,                   // Unix timestamp (secs)
    pub transactions: Vec<String>,        // Lista de tx IDs incluidas
    pub quorum_votes: u64,               // Cantidad de votos recibidos
    pub total_validators: u64,           // Total de validators activos
}
```

### Hash del Bloque

```
Block Hash = SHA-256(
    height + parent_hash + proposer + timestamp +
    transactions_joined_with_comma +
    quorum_votes + total_validators
)
```

---

## Quorum Verification

### Algoritmo

```rust
// Quorum requirement: supermajority (ceil de 2/3)
fn is_quorum_reached(votes: usize, total_validators: u64) -> bool {
    let required = (total_validators * 2 + 2) / 3;  // ceil(2/3 * N)
    votes >= required as usize
}
```

### Tabla de Quorum

| Total Validators | Mínimo para Quorum | Tolerancia a Fallos |
|---|---|---|
| 1 | 1 | 0 |
| 2 | 2 | 0 |
| 3 | 2 | 1 |
| 4 | 3 | 1 |
| 5 | 4 | 1 |
| 7 | 5 | 2 |
| 10 | 7 | 3 |
| 13 | 9 | 4 |

### Verificación de Votos (event_loop.rs)

```rust
async fn handle_vote(swarm, tx_id, peer_id, propagation_source, node_state, topic) {
    // 1. Verificar que voter_id es un validador conocido
    // 2. Verificar firma Ed2v219 (handle_signed_vote)
    // 3. Guardar voto en DB: votes:{tx_id}:{validator_id}
    // 4. Contar votos: votes:{tx_id}:count
    // 5. Si count >= quorum → create_block()
}
```

---

## Signatura Ed25519

### Configuración (main.rs)

```rust
// Generar o cargar clave Ed25519 persistente
let keypair = libp2p::identity::ed25519::Keypair::generate();
let keypair = if let Ok(bytes) = std::fs::read(&persistent_keypath) {
    // Cargar clave existente
} else {
    // Generar nueva
};

// Convertir libp2p keypair a ed25519_dalek
let keypair_bytes = keypair.to_bytes();
let mut private_key_bytes = [0u8; 32];
private_key_bytes.copy_from_slice(&keypair_bytes[..32]);
let signing_key = Arc::new(Mutex::new(Some(
    ed25519_dalek::SigningKey::from_bytes(&private_key_bytes)
)));
let verifying_key = Arc::new(
    ed25519_dalek::VerifyingKey::from(signing_key.lock().unwrap().as_ref().unwrap())
);
```

### Operaciones Criptográficas

| Operación | Función | Latencia típica |
|---|---|---|
| **Generar clave** | `Ed25519KeyPair::generate()` | ~0.5ms |
| **Firmar vote** | `signing_key.sign(bytes)` | ~0.2ms |
| **Verificar firma** | `verifying_key.verify_strict(bytes, sig)` | ~0.3ms |

### SignedVote Structure

```rust
pub struct SignedVote {
    pub vote: Vote,             // { tx_id, voter_id, validator_id, timestamp }
    pub signature: Signature,   // Ed25519 signature (64 bytes)
}
```

### Verificación en Event Loop (event_loop.rs)

```rust
async fn handle_signed_vote(swarm, signed_vote, propagation_source, node_state, topic) {
    // 1. Obtener verifying key del voter desde DB
    let vk_key = format!("verifying_key:{}", voter_id);
    let vk_bytes = node_state.db.get(vk_key.as_bytes())?;
    
    // 2. Verificar firma
    verifying_key.verify_strict(
        &signed_vote.vote.to_bytes(),
        &signed_vote.signature
    )?;
    
    // 3. Si OK → forward a handle_vote()
    // 4. Si fail → TRANSACTIONS_REJECTED.inc();
}
```

---

## Slashing Mechanism

### Implementación (config/node.rs:238-267)

```rust
pub struct SlashingEvent {
    pub validator_id: String,
    pub block_height: u64,
    pub reason: String,              // "DOUBLE_VOTE" | "OFFLINE" | ...
    pub timestamp: u64,
    pub evidence: String,
}

pub fn record_slashing_event(&self, event: SlashingEvent) -> anyhow::Result<()> {
    let key = format!("slashing:{}", event.validator_id);
    let mut events: Vec<SlashingEvent> = ...;
    events.push(event);
    self.db.put(key.as_bytes(), bincode::serialize(&events)?)?;
    SLASHING_EVENTS.inc();
    Ok(())
}

pub fn is_slashed(&self, validator_id: &str) -> bool {
    // Validator está slashed si tiene 2+ eventos de slashing
    self.db.get(key.as_bytes())...
        .map(|events| events.len() >= 2)
        .unwrap_or(false)
}
```

### Doble Vote Detection (event_loop.rs)

```rust
// Detectar si un validator firmó 2 bloques/votos diferentes para la misma tx
async fn detect_double_vote(node_state, vote) {
    let existing_votes = get_votes_for_tx(node_state, vote.vote.tx_id);
    for existing in existing_votes {
        if existing.validator_id == vote.validator_id && existing != &vote {
            // DOUBLE VOTE DETECTED!
            record_slashing_event(node_state, SlashingEvent {
                validator_id: vote.validator_id,
                reason: "DOUBLE_VOTE".to_string(),
                ...
            });
        }
    }
}
```

### Métricas de Slashing

| Métrica | Tipo | Descripción |
|---|---|---|
| `ebpf_node_slashing_events_total` | IntCounter | Total eventos de slashing |
| `ebpf_node_slashing_double_vote_total` | IntCounter | Double-votes detectados |

---

## Checkpoints

### Implementación (config/node.rs:269-302)

```rust
pub const CHECKPOINT_INTERVAL: u64 = 100;

pub struct Checkpoint {
    pub height: u64,                   // 100, 200, 300, ...
    pub state_root: String,            // Hash del bloque
    pub timestamp: u64,
    pub validators: Vec<String>,
    pub signature: Vec<u8>,
}

pub fn create_checkpoint(&self, block: &Block) -> anyhow::Result<Checkpoint> {
    let checkpoint = Checkpoint { ... };
    self.db.put(format!("checkpoint:{}", checkpoint.height), ...)?;
    Ok(checkpoint)
}
```

### Frecuencia

```
Cada 100 bloques se genera un Checkpoint:
  Block 100 → Checkpoint(height=100)
  Block 200 → Checkpoint(height=200)
  ...
```

### Propósito

1. **Recuperación rápida**: Nuevo nodo sincroniza desde último checkpoint
2. **Integridad**: Verificación periódica del estado del chain
3. **Pruning**: Bloques anteriores al checkpoint pueden ser garbage collected

---

## Generación de Genesis Block

```rust
// main.rs: Inicialización automática del genesis block
let latest_height: Option<u64> = db.get(b"latest_height")...;

if latest_height.is_none() || latest_height.unwrap() == 0 {
    let genesis_block = Block {
        height: 0,
        hash: genesis_block.compute_hash(),
        parent_hash: "0x0".to_string(),
        proposer: local_peer_id_for_genesis.clone(),
        timestamp: genesis_timestamp,
        transactions: Vec::new(),
        quorum_votes: 0,
        total_validators: 0,
    };
    db.put("block:0", bincode::serialize(&genesis_block)?)?;
    db.put("latest_height", bincode::serialize(&0u64)?)?;
}
```

---

## Referencias

- [ADR-002: Consensus Algorithm](../adr/002-consensus-algorithm.md)
- [config/node.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/config/node.rs)
- [main.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/main.rs)
- [event_loop.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/p2p/event_loop.rs)
