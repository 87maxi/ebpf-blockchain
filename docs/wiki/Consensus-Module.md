# Consensus Module

Consenso Proof of Stake con rotación de proponentes, quorum 2/3, firmas Ed25519 y mecanismo de slashing.

---

## Arquitectura del Consenso

```
┌─────────────────────────────────────────────────────────────────────┐
│                        CONSENSUS POSE                                │
│                                                                      │
│  ┌──────────────┐    ┌───────────────┐    ┌────────────────────┐   │
│  │ Proposer     │    │ Quorum        │    │ Slashing           │   │
│  │ Rotation     │    │ Verification  │    │ Mechanism          │   │
│  │              │    │               │    │                    │   │
│  │ Round-robin  │    │ 2/3 de       │    │ Double-vote        │   │
│  │ Deterministic│    │ validadores  │    │ Offline penalty    │   │
│  │ based on     │    │ deben firmar  │    │ Validator set      │   │
│  │ height % N   │    │               │    │ management         │   │
│  └──────────────┘    └───────────────┘    └────────────────────┘   │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │                    Block Lifecycle                           │   │
│  │                                                              │   │
│  │  [Pending Txs] → [Proposer selects] → [Create Block]         │   │
│  │      → [Sign with Ed25519] → [Gossip Broadcast]              │   │
│  │      → [Peers verify] → [Collect 2/3 votes]                  │   │
│  │      → [Block finalized] → [Append to chain]                  │   │
│  │      → [Checkpoint cada 100 blocks]                           │   │
│  └──────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────┘
```

---

## Proposer Rotation

### Algoritmo Determinístico

```rust
// Ubicación: ebpf-node/src/config/node.rs

fn get_next_proposer(height: u64, validators: &[PublicKey]) -> usize {
    height as usize % validators.len()
}
```

### Ejemplo de Rotación (3 validators)

```
Height 0 → Validator 0  (0 % 3 = 0)
Height 1 → Validator 1  (1 % 3 = 1)
Height 2 → Validator 2  (2 % 3 = 2)
Height 3 → Validator 0  (3 % 3 = 0)
Height 4 → Validator 1  (4 % 3 = 1)
...
```

La rotación es **determinística**: todos los nodos calculan el mismo proponente para cada altura sin comunicación adicional.

### Propiedades

| Propiedad | Descripción |
|---|---|
| **Determinismo** | Mismo proponente para todos los nodos a igual height |
| **Fairness** | Cada validador propone exactamente 1 de cada N bloques |
| **Sin comunicación** | No se requiere handshake para seleccionar proponente |
| **Resistencia** | Slashing protege contra validadores que no proponen |

---

## Generación de Bloques

### Estructura del Bloque

```rust
pub struct Block {
    pub height: u64,                      // 0, 1, 2, ...
    pub hash: [u8; 32],                   // SHA-256 de todos los campos
    pub parent_hash: [u8; 32],            // Hash del bloque anterior
    pub proposer: PublicKey,              // Ed25519 public key
    pub timestamp: u64,                   // Unix timestamp
    pub transactions: Vec<Transaction>,   // Transacciones incluidas
    pub quorum_votes: Vec<SignedVote>,    // Votos del quorum
    pub total_validators: u64,            // Total de validators activos
}
```

### Cálculo del Hash

```
Block Hash = SHA-256(
    height (8 bytes) +
    parent_hash (32 bytes) +
    proposer (32 bytes) +
    timestamp (8 bytes) +
    transactions_root (32 bytes, Merkle-like) +
    quorum_votes_root (32 bytes) +
    total_validators (8 bytes)
)
```

### Flujo de Creación

```
1. Propositor seleccionado (height % N)
        │
        ▼
2. Recolectar transacciones pendientes de la mempool
        │
        ▼
3. Ordenar por nonce (prevención de replay)
        │
        ▼
4. Crear bloque con transacciones
   - Calcular hash
   - Firmar con clave privada Ed25519
        │
        ▼
5. Broadcast vía Gossipsub:
   "/ebpf-blockchain/consensus/1.0.0"
        │
        ▼
6. Otros validadores reciben y validan:
   - Verificar firma del proponente
   - Verificar parent_hash == último bloque conocido
   - Verificar transacciones (nonces, signatures)
        │
        ▼
7. Emitir SignedVote si válido:
   Vote { tx_id, voter_id, validator_id, timestamp }
   Firmado con Ed25519
        │
        ▼
8. Recopilar votos hasta alcanzar 2/3 del total
        │
        ▼
9. Agregar quorum_votes al bloque
        │
        ▼
10. Append a chain en RocksDB
        │
        ▼
11. Cada 100 blocks: crear Checkpoint
    Checkpoint { height, state_root, timestamp,
                 validators, signature }
```

---

## Quorum Verification

### Requisito: 2/3 Mayoría Superior

```rust
// Quorum requirement: supermajority
fn is_quorum_reached(votes: &[SignedVote], total_validators: u64) -> bool {
    let required = (total_validators * 2 + 2) / 3;  // ceil(2/3 * N)
    votes.len() >= required as usize
}
```

### Ejemplos

| Total Validators | Mínimo para Quorum | Tolerancia a Fallos |
|---|---|---|
| 3 | 2 | 1 |
| 4 | 3 | 1 |
| 5 | 4 | 1 |
| 7 | 5 | 2 |
| 10 | 7 | 3 |
| 13 | 9 | 4 |

### Verificación de Votos

```rust
fn verify_vote(vote: &SignedVote, validators: &[PublicKey]) -> bool {
    // 1. Verificar que voter_id es un validador conocido
    if !validators.contains(&vote.validator_id) {
        return false;
    }
    
    // 2. Verificar firma Ed25519
    if !ed25519_dalek::verify(&vote.signature, vote.vote.hash(), &vote.validator_id) {
        return false;
    }
    
    // 3. Verificar que no existe double-vote
    if !replay_protection.check_vote(&vote) {
        return false;
    }
    
    true
}
```

---

## Signatura Ed25519

### Configuración

```rust
// Ubicación: ebpf-node/src/main.rs

// Generar o cargar clave Ed25519
let signing_key = Ed25519KeyPair::generate(&mut OsRng);
let verifying_key = signing_key.verifying_key();

// Persistir en RocksDB para recuperación tras reinicio
db.store_validator_key(&verifying_key, &signing_key);
```

### Operaciones Criptográficas

| Operación | Función | Latencia típica |
|---|---|---|
| **Generar clave** | `Ed25519KeyPair::generate()` | ~0.5ms |
| **Firmar bloque** | `signing_key.sign(hash)` | ~0.2ms |
| **Verificar firma** | `verifying_key.verify(hash, signature)` | ~0.3ms |
| **Verificar 2/3 votos** | Loop de N verificaciones | ~0.3ms × N |

### Identidad del Nodo

```
Cada nodo genera un par de claves Ed25519 único:
┌────────────────────────────────────┐
│ Node Identity                      │
│                                    │
│ PublicKey: 9f86d081884c7d65...    │  → ID del nodo, firma bloques
│ SecretKey: 4f44fbb0a8246fd4...    │  → Secreto, nunca se comparte
│                                    │
│ Persistido en:                     │
│ /var/lib/ebpf-blockchain/data/{host}/validator_key  │
└────────────────────────────────────┘
```

---

## Slashing Mechanism

### Eventos de Slashing

```rust
pub enum SlashingReason {
    DOUBLE_VOTE,      // Validador firmó 2 bloques diferentes a misma altura
    OFFLINE,          // Validador no propuso en K turnos consecutivos
    INVALID_BLOCK,    // Validador propuso bloque con transacciones inválidas
    ECLIPSE_DETECTED, // Validador muestra comportamiento de nodo eclipsado
}

pub struct SlashingEvent {
    pub validator_id: PublicKey,
    pub block_height: u64,
    pub reason: SlashingReason,
    pub timestamp: u64,
    pub evidence: Vec<u8>,
}
```

### Ejecución de Slashing

```
Se detecta violación (ej: double-vote)
        │
        ▼
1. Registrar SlashingEvent en RocksDB
        │
        ▼
2. Marcar validador como slashed en el state
        │
        ▼
3. Remover del validator set activo
        │
        ▼
4. Broadcast evento vía Gossipsub
        │
        ▼
5. Todos los nodos actualizan su validator set
        │
        ▼
6. Proposer rotation se recalcula con N-1 validators
        │
        ▼
7. Eventualmente: reinstate si se implementa unbonding period
```

### Métricas de Slashing

| Métrica | Tipo | Descripción |
|---|---|---|
| `slashing_events_total` | Counter | Total de eventos de slashing |
| `slashing_double_vote_total` | Counter | Double-votes detectados |
| `slashing_offline_total` | Counter | Validadores offline penalizados |
| `validator_count` | Gauge | Validadores activos actuales |

---

## Checkpoints

### Frecuencia y Propósito

```
Cada 100 bloques se genera un Checkpoint:

Checkpoint {
    height: 100, 200, 300, ...
    state_root: hash_del_estado_completo
    timestamp: unix_timestamp
    validators: [PublicKey1, PublicKey2, ...]
    signature: Ed25519_signed(state_root)
}
```

### Propósito

1. **Recuperación rápida**: Nuevo nodo puede sincronizar desde último checkpoint
2. **Integridad**: Verificación periódica del estado del chain
3. **Pruning**: Bloques anteriores al checkpoint pueden ser garbage collected

---

## Integración con P2P

```
                    ┌─────────────────────────────┐
                    │   Gossipsub Topic           │
                    │   /ebpf-blockchain/         │
                    │   consensus/1.0.0           │
                    └──────────┬──────────────────┘
                               │
              ┌────────────────┼────────────────┐
              ▼                ▼                ▼
       [Block Proposal]  [Vote]         [Slashing Event]
              │                │                │
              ▼                ▼                ▼
       [Receive block]  [Verify + Vote]   [Update state]
              │                │                │
              └────────────────┼────────────────┘
                               ▼
                    [Collect 2/3 votes]
                               │
                               ▼
                    [Finalize block → RocksDB]
```

---

## Referencias

- [ADR-002: Consensus Algorithm](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/002-consensus-algorithm.md)
- [config/node.rs — Tipos de datos](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/config/node.rs)
- [main.rs — Inicialización de consenso](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/main.rs)
- [Simulation Tool — Quorum format](https://github.com/87maxi/ebpf-blockchain/blob/main/tools/ebpf-simulation/src/main.rs)
