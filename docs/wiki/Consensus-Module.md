# Consensus Module

Consenso Proof of Stake con rotación de proponentes, quorum 2/3, firmas Ed25519 y mecanismo de slashing. Implementado en `config/node.rs` y `p2p/event_loop.rs`.

---

## Arquitectura del Consenso

```mermaid
graph TB
    subgraph Consensus["CONSENSUS PoS"]
        direction TB

        subgraph Proposer["Proposer Rotation"]
            P1["height % validators"]
            P2["Round-robin"]
            P3["Deterministic<br/>No handshake"]
            P4["validator_peers:<br/>Arc&lt;Mutex&lt;Vec&gt;&gt;"]
            P5["proposer_rotation:<br/>Arc&lt;Mutex&lt;u64&gt;&gt;"]
        end

        subgraph Quorum["Quorum Verification"]
            Q1["(total * 2 + 2) / 3<br/>= ceil(2/3 * N)"]
            Q2["Supermajority<br/>3 validators: 2<br/>5 validators: 4<br/>7 validators: 5"]
            Q3["verify_vote():<br/>1. Is validator?<br/>2. Ed25519 sig?<br/>3. No double-vote"]
        end

        subgraph Slashing["Slashing Mechanism"]
            S1["DOUBLE_VOTE"]
            S2["OFFLINE"]
            S3["INVALID_BLOCK"]
        end

        subgraph BlockLifecycle["Block Lifecycle"]
            B1["[Pending Txs]"] --> B2["[Proposer select]"] --> B3["[Create Block]"]
            B3 --> B4["[Sign Ed25519]"] --> B5["[Gossip Broadcast]"]
            B5 --> B6["[Peers verify + vote]"] --> B7["[Collect 2/3 votes]"]
            B7 --> B8["[Block finalized]"] --> B9["[Append chain → RocksDB]"]
            B9 --> B10["[Checkpoint cada 100 blocks]"]
        end

        subgraph Timeout["Consensus Timeout"]
            T1["CONSENSUS_ROUND_TIMEOUT_SECS = 30"]
            T2["Si no hay quorum en 30s → limpiar estado de votes"]
            T3["Keys cleanup: votes:{tx_id}:*"]
            T4["Timeout marker: consensus_timeout:{tx_id}"]
        end
    end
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

```mermaid
graph LR
    H0["Height 0"] -->|"idx=0"| V0["Validator 0"]
    V0 -->|"next idx=1"| H1["Height 1"]
    H1 -->|"idx=1"| V1["Validator 1"]
    V1 -->|"next idx=2"| H2["Height 2"]
    H2 -->|"idx=2"| V2["Validator 2"]
    V2 -->|"next idx=0 (wrap)"| H3["Height 3"]
    H3 -->|"idx=0"| V0
    H3 -->|"next idx=1"| H1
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

```mermaid
flowchart LR
    subgraph inputs["SHA-256 Inputs"]
        I1["height"]
        I2["parent_hash"]
        I3["proposer"]
        I4["timestamp"]
        I5["transactions_joined_with_comma"]
        I6["quorum_votes"]
        I7["total_validators"]
    end

    subgraph hash["Block Hash = SHA-256(...)"]
        H["0x{hex hash}"]
    end

    I1 --> hash
    I2 --> hash
    I3 --> hash
    I4 --> hash
    I5 --> hash
    I6 --> hash
    I7 --> hash
    hash --> H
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

```mermaid
flowchart LR
    B100["Block 100"] --> CP100["Checkpoint(height=100)"]
    B200["Block 200"] --> CP200["Checkpoint(height=200)"]
    B300["Block 300"] --> CP300["Checkpoint(height=300)"]
    B400["Block 400"] --> CP400["Checkpoint(height=400)"]

    style CP100 fill:#4caf50,color:#fff
    style CP200 fill:#4caf50,color:#fff
    style CP300 fill:#4caf50,color:#fff
    style CP400 fill:#4caf50,color:#fff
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
