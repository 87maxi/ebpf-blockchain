# eBPF Blockchain Laboratory - Análisis Exhaustivo de Implementación

## 📊 Estado Actual del Proyecto (Audit 2026-12-22)

### Arquitectura Base Implementada

| Componente | Estado Actual | % Completado | Bloqueantes Críticos |
| --- | --- | --- | --- |
| **eBPF Manager (XDP/KProbes)** | ✅ Funcional | 90% | Ninguno - estable |
| **P2P Network (libp2p)** | 🟡 Parcial | 85% | Sin validación temprana en gossipsub |
| **Consensus Engine** | 🔴 Crítico | 30% | Sin estructura formal de bloques |
| **Security Module** | ✅ Funcional | 80% | Sybil/Replay operativos |
| **Storage (RocksDB)** | ✅ Completo | 100% | Column families definidas |
| **API Layer (Axum)** | ✅ Completo | 100% | 13 endpoints funcionales |
| **Observability (GLPM)** | ✅ Completo | 100% | 11 dashboards, 22 alertas |

### Bloqueantes Críticos Identificados

```mermaid
flowchart LR
    B1[Bloqueante 1:<br/>Sin estructura formal<br/>de Block] --> I1[Impacto:<br/>No hay integridad<br/>verificable]
    
    B2[Bloqueante 2:<br/>Sin state_root<br/>en bloques] --> I1
    
    B3[Bloqueante 3:<br/>Sin validación<br/>temprana en Gossipsub] --> I2[Impacto:<br/>Nodo actúa como<br/>amplificador DDoS]
    
    B4[Bloqueante 4:<br/>Firmas Ed25519<br/>individuales] --> I3[Impacto:<br/>Verificación O(N)<br/>ineficiente]
    
    B5[Bloqueante 5:<br/>SHA-256 para hashes] --> I4[Impacto:<br/>Susceptible a<br/>length extension]
    
    I1 & I2 & I3 & I4 --> CORE[Impacto General:<br/>Blockchain no funcional]
```

### Dependencias Críticas (Cargo.toml)

```toml
[workspace.dependencies]
# eBPF
aya = { version = "0.13.1" }
aya-ebpf = { version = "0.1.0" }

# Networking
libp2p = { version = "0.54", features = [
    "tcp", "dns", "quic", "gossipsub", 
    "noise", "yamux", "kad", "identify", 
    "macros", "tokio", "mdns", 
    "request-response", "cbor"
] }

# Storage
rocksdb = { version = "0.21" }

# API
axum = { version = "0.7", features = ["ws"] }
tokio = { version = "1.0", features = ["full"] }

# Criptografía (actual)
sha2 = { version = "0.10" }
ed25519-dalek = { version = "2.0" }

# Serialización
serde = { version = "1.0", features = ["derive"] }
bincode = { version = "1.3" }

# ZK-SNARK (nuevo)
ark-bls12-381 = "0.4"
ark-groth16 = "0.4"
ark-relations = "0.4"
ark-ff = "0.4"
ark-snark = "0.4"
ark-serialize = "0.4"
```

* * *

## 🎯 Objetivo Final del Proyecto

El eBPF Blockchain Laboratory es un **laboratorio experimental de investigación** diseñado para:

1.  **Validar arquitecturas blockchain avanzadas** mediante implementación de PoC funcional
    
2.  **Comparar tecnologías criptográficas** (ZK-SNARK vs FHE vs criptografía tradicional)
    
3.  **Simular ataques de red** en laboratorio controlado con topología de 7 nodos
    
4.  **Generar conocimiento técnico validado** con benchmarks, benchmarks comparativos y ADRs
    

### Stack Tecnológico Final Planeado

| Capa | Tecnología | Propósito |
| --- | --- | --- |
| **Kernel-level** | eBPF/Aya | Filtrado XDP, observabilidad KProbes |
| **P2P** | libp2p | Gossipsub, QUIC, mDNS, DHT |
| **Consenso** | PoS 2/3 | Propuesta → PreVote → PreCommit → Commit |
| **Privacidad** | ZK-SNARK | Groth16 + BLS12-381 + Poseidon |
| **Storage** | RocksDB | Column families para blocks/shreds/nullifiers |
| **Infraestructura** | Kata Containers | MicroVM isolation con CAP_BPF |

### Objetivo Final de Métricas

| Métrica | Objetivo | Cómo Medir |
| --- | --- | --- |
| Tiempo de compilación núcleo | < 1 min | `time cargo build -p ebpf-node-core` |
| Tiempo generación proof ZK | < 30s | Benchmark con criterion |
| Tiempo verificación proof | < 20ms | Benchmark con criterion |
| Tamaño proof ZK | < 500 bytes | `bincode::serialize(&proof).len()` |
| Throughput Turbine | > 1000 shreds/s | Benchmark red simulada |
| Cobertura tests | > 80% | `cargo tarpaulin` |

* * *

## 🔍 Análisis de Tecnologías Clave

### ZK-SNARK (arkworks)

**Por qué ZK-SNARK:**
| Aspecto | ZK-SNARK (arkworks) | FHE (tfhe-rs) |
| --- | --- | --- |
| Tamaño de proof | 192-500 bytes | 1-10 KB |
| Tiempo generación | 5-30s | 30-60s |
| Tiempo verificación | 5-20ms | 50-200ms |
| Costo on-chain | ✅ Bajo | 🔴 Muy alto |
| Madurez | ✅ Madura | 🟡 Emergente |

**Componentes requeridos:**

*   `ark-bls12-381`: Curva elíptica BLS12-381
    
*   `ark-groth16`: Implementación Groth16
    
*   `ark-relations`: Circuitos R1CS
    
*   `poseidon-hash`: Hash compatible con circuitos ZK
    

### Merkle Trees para ZK

**Tipo requerido:** Incremental Merkle Tree
**Complejidad:** O(log N) en lugar de O(N)
**Mecanismo:**

1.  Actualizar hoja individual con `update_leaf()`
    
2.  Recalcular solo path hacia root (no todo el árbol)
    
3.  Mantener proof de inclusión para cualquier leaf
    
4.  Verificación en O(log N) con sibling path
    

### Column Families RocksDB

| Column Family | Propósito | Key Format |
| --- | --- | --- |
| `blocks` | Bloques completos | `block:{height:010}` |
| `shreds` | Shreds de datos | `slot:010:index:010` |
| `transactions` | Transacciones | `tx:{hash}` |
| `state` | Estado cuentas | `account:{pubkey}` |
| `nullifiers` | Nullifiers ZK | `nullifier:{hash:32}` |
| `metadata` | Metadata sistema | `key:{name}` |

* * *

## 🧪 Estrategia de Testing sin Kata Containers

### Stack de Testing Recomendado

| Capa | Herramienta | Propósito | Costo |
| --- | --- | --- | --- |
| **Unit Tests** | `cargo test` + `tarpaulin` | Tests individuales | ~5MB |
| **Integration** | `testcontainers` | Docker-based | ~50MB |
| **eBPF Testing** | `cargo-ebpf` + `llvm` | Validación eBPF | ~10MB |
| **P2P Testing** | `kubetest` o mocks | Simulación red | ~20MB |
| **Load Testing** | `wrk` + `hey` | API performance | ~50MB |
| **Lab Testing** | LXD/LXC (7 nodos) | Topología real | ~1.5GB |

### Configuración de Testing con LXD/LXC

```bash
# script/setup-test-lab.sh
#!/bin/bash

# Crear bridge LXD (si no existe)
sudo lxc network create lxdbr1 --type bridge \
  -- ipv4.address 192.168.2.1/24 \
  -- ipv4.nat true

# Crear 7 nodos (3 validadores, 2 víctimas, 2 atacantes)
NAMES=(ebpf-node-1 ebpf-node-2 ebpf-node-3 \
       ebpf-victim-1 ebpf-victim-2 \
       ebpf-attacker-1 ebpf-attacker-2)

IPS=(210 211 212 220 221 230 231)

for i in {0..6}; do
    sudo lxc launch ubuntu:22.04 ${NAMES[$i]} \
      --create-profile default \
      --config network.0.ipv4.address=192.168.2.${IPS[$i]} \
      --config raw.lxc="security.nesting=false"
done
```

### Testcontainers para Pruebas de Integración

```rust
#[tokio::test]
async fn test_zk_prover_with_rocksdb() {
    let rocksdb_container = clients::Cli::default()
        .run(GenericImage::new("rocksdb:latest", "rocksdb"));
    
    let node_container = clients::Cli::default()
        .run(GenericImage::new("ebpf-blockchain:latest", "node"));
    
    sleep(Duration::from_secs(5)).await;
    
    let proof = test_prover(&node_container).await;
    assert!(prove::verify(&proof).await);
    
    node_container.close().unwrap();
    rocksdb_container.close().unwrap();
}

#[tokio::test]
async fn test_merkle_tree_update_performance() {
    let mut tree = IncrementalMerkleTree::new(depth: 20, leaf_count: 1000);
    
    let start = std::time::Instant::now();
    
    for i in 0..100 {
        let new_leaf = generate_random_leaf();
        tree.update_leaf(i, new_leaf);
    }
    
    let elapsed = start.elapsed();
    
    assert!(elapsed.as_millis() < 30_000, 
            "Merkle tree update too slow: {}ms", elapsed.as_millis());
}
```

### Benchmarks con Criterion

```rust
fn benchmark_proof_generation(c: &mut Criterion) {
    let circuit = MerkleProofCircuit {
        leaf: Some(Fr::from(1u64)),
        secret: Some(Fr::from(2u64)),
        path: Some(vec![Fr::from(3u64); 20]),
        path_bits: Some(vec![false; 20]),
        root: Fr::from(4u64),
        nullifier: Fr::from(5u64),
        depth: 20,
    };
    
    c.bench_function("Groth16 proof generation", |b| {
        b.iter(|| {
            Groth16::<Bls12_381>::prove(circuit.clone())
        })
    });
}

criterion_group!(
    name = zk_benches;
    config = Criterion::default().sample_size(10);
    targets = benchmark_proof_generation
);
```

* * *

## 🏗️ Roadmap de Implementación Evolutiva

### Fase 0: Preparación (1 semana)

**Objetivo:** Configurar el entorno de desarrollo y verificar que todo funcione antes de implementar features.

#### 0.1 Setup del Workspace

**Criterios de aceptación:**
| ID | Criterio | Estado |
| --- | --- | --- |
| 0.1.1 | `cargo workspace` ejecuta sin errores | ⬜ |
| 0.1.2 | Todos los crates tienen `Cargo.toml` configurados | ⬜ |
| 0.1.3 | `cargo build --workspace` ejecuta en < 5 minutos | ⬜ |
| 0.1.4 | Dependencias críticas en versiones estables | ⬜ |

**Verificación:**

```bash
# Build completo
cargo build --workspace --release

# Tests unitarios
cargo test --workspace --lib

# Coverage básica
cargo tarpaulin --workspace --out Xml --output-dir ./target/coverage
```

#### 0.2 Verificación de eBPF Environment

**Criterios de aceptación:**
| ID | Criterio | Estado |
| --- | --- | --- |
| 0.2.1 | `cargo ebpf check` ejecuta sin errores | ⬜ |
| 0.2.2 | Kernel tiene soporte eBPF | ⬜ |
| 0.2.3 | clang 14+ está instalado | ⬜ |
| 0.2.4 | llvm-tools-preview disponible | ⬜ |

**Verificación:**

```bash
# Verificar kernel eBPF support
zgrep BPF /proc/config.gz

# Verificar clang version
clang --version

# Verificar cargo-ebpf
cargo ebpf --version
```

* * *

### Fase 1: Núcleo Blockchain (2-3 semanas)

#### 1.1 Estructura Formal de Bloques

**Descripción:** Implementar el modelo de datos de bloque que será la base de todo el sistema.
**Criterios de aceptación detallados:**
| ID | Criterio | Implementación Esperada | Estado |
| --- | --- | --- | --- |
| 1.1.1 | `BlockHeader` estructurado | Campos: height, timestamp, proposer_id, prev_hash, tx_root, state_root, merkle_root, total_validators | ⬜ |
| 1.1.2 | Hash computation | Usar BLAKE3, no SHA-256 | ⬜ |
| 1.1.3 | Block serialization | bincode::serialize() / deserialize() reversibles | ⬜ |
| 1.1.4 | Block verification | función `verify()` que valide estructura y hashes | ⬜ |
| 1.1.5 | Tests de integridad | block_hash_deterministic, block_verify_positive, block_verify_negative | ⬜ |

**Implementación referencia:**

```rust
// crates/ebpf-node-core/src/domain/entities/block.rs
use blake3::Hasher;
use serde::{Serialize, Deserialize};
use crate::domain::error::DomainError;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BlockHeader {
    pub height: u64,
    pub timestamp: u64,
    pub proposer_id: PeerId,
    pub prev_hash: [u8; 32],
    pub tx_root: [u8; 32],
    pub state_root: [u8; 32],
    pub merkle_root: [u8; 32],
    pub total_validators: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub header: BlockHeader,
    pub transactions: Vec<Transaction>,
    pub signatures: Vec<Signature>,
    pub nullifiers: Vec<[u8; 32]>, // Para ZK
}

impl Block {
    pub fn compute_hash(&self) -> [u8; 32] {
        let mut hasher = Hasher::new();
        hasher.update(&bincode::serialize(&self.header).unwrap());
        hasher.update(&self.header.tx_root);
        hasher.update(&self.header.state_root);
        *hasher.finalize().as_bytes()
    }
    
    pub fn verify(&self) -> Result<(), DomainError> {
        let computed_hash = self.compute_hash();
        if self.header.computed_hash != computed_hash {
            return Err(DomainError::InvalidBlockHash);
        }
        
        for tx in &self.transactions {
            if !tx.verify() {
                return Err(DomainError::InvalidTransaction);
            }
        }
        
        let mut nullifier_set = HashSet::new();
        for nullifier in &self.nullifiers {
            if !nullifier_set.insert(nullifier) {
                return Err(DomainError::DuplicateNullifier);
            }
        }
        
        Ok(())
    }
}
```

#### 1.2 Migración SHA-256 → BLAKE3

**Descripción:** Reemplazar SHA-256 por BLAKE3 en todos los puntos críticos.
**Criterios de aceptación:**
| ID | Criterio | Impacto | Estado |
| --- | --- | --- | --- |
| 1.2.1 | Bloques usan BLAKE3 | Integridad mejorada | ⬜ |
| 1.2.2 | P2P messages usan BLAKE3 | Resistente a length extension | ⬜ |
| 1.2.3 | ZK circuits usan BLAKE3 | Consistency con sistema principal | ⬜ |
| 1.2.4 | Tests migrados | No regresiones | ⬜ |
| 1.2.5 | Benchmarks comparativos | Confirmar 10x+ improvement | ⬜ |

**Implementación:**

```rust
// crates/ebpf-node-infra/src/crypto/hash.rs
use blake3::Hasher;

pub struct Blake3Hasher;

impl Blake3Hasher {
    pub fn hash(data: &[u8]) -> [u8; 32] {
        let hash = blake3::hash(data);
        *hash.as_bytes()
    }
    
    pub fn hash_multiple(data: &[&[u8]]) -> [u8; 32] {
        let mut hasher = Hasher::new();
        for chunk in data {
            hasher.update(chunk);
        }
        *hasher.finalize().as_bytes()
    }
}

pub trait Hashable {
    fn compute_hash(&self) -> [u8; 32];
}

impl Hashable for BlockHeader {
    fn compute_hash(&self) -> [u8; 32] {
        Blake3Hasher::hash(&bincode::serialize(self).unwrap())
    }
}
```

#### 1.3 Validación Temprana en Gossipsub

**Descripción:** Implementar `validate_messages()` para rechazar spam antes de propagar.
**Criterios de aceptación:**
| ID | Criterio | Implementación | Estado |
| --- | --- | --- | --- |
| 1.3.1 | validate_messages enabled | gossipsub config | ⬜ |
| 1.3.2 | message_id_fn determinístico | blake3-based | ⬜ |
| 1.3.3 | Message verification | signature + format check | ⬜ |
| 1.3.4 | Reject mechanism | Drop invalid messages | ⬜ |
| 1.3.5 | Metrics updates | Drop counter en Prometheus | ⬜ |

**Implementación:**

```rust
// crates/feature-networking/src/p2p/gossipsub.rs
use libp2p::gossipsub::{ConfigBuilder, MessageAuthenticity, MessageId};
use blake3;

pub fn create_gossipsub_config(node_key: &ed25519_dalek::Keypair) 
                               -> Result<gossipsub::Behaviour, libp2p::Error> {
    
    let gossipsub_config = gossipsub::ConfigBuilder::default()
        .validate_messages()
        .message_id_fn(|msg| {
            let hash = blake3::hash(&msg.data);
            MessageId::from(hash.as_bytes()[..20].to_vec())
        })
        .max_message_size(1024 * 1024)
        .validation_mode(gossipsub::ValidationMode::Strict)
        .build()
        .expect("Valid gossipsub config");
    
    let mut behaviour = gossipsub::Behaviour::new(
        MessageAuthenticity::Signed(node_key.clone()),
        gossipsub_config
    )?;
    
    behaviour.set_message_validator(|msg: &gossipsub::Message| {
        validate_message(msg)?;
        Ok(())
    });
    
    Ok(behavior)
}

fn validate_message(msg: &gossipsub::Message) -> Result<(), GossipsubError> {
    if msg.data.len() > 1024 * 1024 {
        return Err(GossipsubError::MessageTooLarge);
    }
    
    let msg_type = deserialize_message_type(&msg.data)?;
    match msg_type {
        MessageType::Block | MessageType::Vote | MessageType::Transaction => Ok(()),
        _ => Err(GossipsubError::InvalidMessageType),
    }
}
```

#### 1.4 Máquina de Estados del Consenso (PoS 2/3)

**Descripción:** Implementar un consenso tipo Tendermint simplificado.
**Criterios de aceptación:**
| ID | Criterio | Detalle | Estado |
| --- | --- | --- | --- |
| 1.4.1 | Transiciones de estado | Propose → PreVote → PreCommit → Commit | ⬜ |
| 1.4.2 | Quórum dinámico 2/3 | `(validators * 2 / 3) + 1` | ⬜ |
| 1.4.3 | Timeout handling | Prevote timeout, Commit timeout | ⬜ |
| 1.4.4 | View change | Manejo de cambios de round | ⬜ |
| 1.4.5 | Tests de tolerancia a fallos | 3 validadores, 1 caído | ⬜ |

**Implementación:**

```rust
// crates/feature-consensus/src/engine/consensus.rs
use std::time::Duration;
use tokio::time::Interval;

pub enum ConsensusState {
    Propose,
    PreVote,
    PreCommit,
    Commit,
    Timeout,
}

pub struct ConsensusEngine {
    validators: Vec<Validator>,
    current_state: ConsensusState,
    current_round: u64,
    current_height: u64,
    quorum_threshold: usize,
    timeout: Interval,
}

impl ConsensusEngine {
    pub fn new(validators: Vec<Validator>) -> Self {
        let quorum = calculate_quorum(validators.len());
        
        Self {
            validators,
            current_state: ConsensusState::Propose,
            current_round: 0,
            current_height: 0,
            quorum_threshold: quorum,
            timeout: tokio::time::interval(Duration::from_secs(5)),
        }
    }
    
    pub async fn run(&mut self) -> Result<(), ConsensusError> {
        loop {
            self.timeout.tick().await;
            
            match self.current_state {
                ConsensusState::Propose => self.handle_propose().await?,
                ConsensusState::PreVote => self.handle_prevote().await?,
                ConsensusState::PreCommit => self.handle_precommit().await?,
                ConsensusState::Commit => self.handle_commit().await?,
                ConsensusState::Timeout => self.handle_timeout().await?,
            }
        }
    }
}

fn calculate_quorum(validators: usize) -> usize {
    (validators * 2 / 3) + 1
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn quorum_calculates_correctly() {
        assert_eq!(calculate_quorum(3), 3);
        assert_eq!(calculate_quorum(5), 4);
        assert_eq!(calculate_quorum(10), 7);
    }
}
```

* * *

### Fase 2: ZK-SNARK + Merkle (4 semanas)

#### 2.1 Merkle Tree Incremental

**Descripción:** Implementar un árbol Merkle incremental con actualización eficiente.
**Criterios de aceptación:**
| ID | Criterio | Complejidad | Estado |
| --- | --- | --- | --- |
| 2.1.1 | `update_leaf()` funcional | O(log N) | ⬜ |
| 2.1.2 | `root()` consistente | Siempre actualizado | ⬜ |
| 2.1.3 | `get_proof()` funcional | Devuelve sibling path | ⬜ |
| 2.1.4 | `verify_proof()` funcional | Valida proof correctamente | ⬜ |
| 2.1.5 | Benchmarks merkle_performance | < 30s para 1000 actualizaciones | ⬜ |

**Implementación:**

```rust
// crates/experimental-zk/src/merkle/incremental_tree.rs
use blake3::Hasher;
use std::collections::HashMap;

pub struct IncrementalMerkleTree {
    nodes: HashMap<(u32, u32), [u8; 32]>,
    leaves: Vec<[u8; 32]>,
    depth: u32,
}

impl IncrementalMerkleTree {
    pub fn new(depth: u32, num_leaves: usize) -> Self {
        let mut leaves = Vec::with_capacity(num_leaves);
        for _ in 0..num_leaves {
            leaves.push([0u8; 32]);
        }
        
        Self {
            nodes: HashMap::new(),
            leaves,
            depth,
        }
    }
    
    pub fn update_leaf(&mut self, index: usize, new_leaf: [u8; 32]) {
        self.leaves[index] = new_leaf;
        self.nodes.insert((0, index as u32), new_leaf);
        
        let mut current_index = index as u32;
        for level in 0..self.depth {
            let parent_index = current_index / 2;
            let sibling_index = if current_index % 2 == 0 {
                current_index + 1
            } else {
                current_index - 1
            };
            
            let left = if current_index % 2 == 0 {
                self.nodes[&(level, current_index)]
            } else {
                self.nodes[&(level, sibling_index)]
            };
            
            let right = if current_index % 2 == 0 {
                self.nodes[&(level, sibling_index)]
            } else {
                self.nodes[&(level, current_index)]
            };
            
            let parent_hash = self.hash_pair(&left, &right);
            self.nodes.insert((level + 1, parent_index), parent_hash);
            
            current_index = parent_index;
        }
    }
    
    pub fn verify_proof(proof: &MerkleProof, root: &[u8; 32]) -> bool {
        let mut current = proof.leaf;
        
        for sibling in &proof.siblings {
            let (left, right) = if sibling.is_right {
                (sibling.hash, current)
            } else {
                (current, sibling.hash)
            };
            
            current = hash_pair(&left, &right);
        }
        
        &current == root
    }
}
```

#### 2.2 Poseidon Hash para ZK

**Descripción:** Implementar Poseidon hash optimizado para circuitos ZK.
**Criterios de aceptación:**
| ID | Criterio | Target | Estado |
| --- | --- | --- | --- |
| 2.2.1 | `poseidon_hash_gadget()` implementado | Funcional en R1CS | ⬜ |
| 2.2.2 | 57 partial rounds, 8 full rounds | Parámetros correctos | ⬜ |
| 2.2.3 | Compatibilidad BLS12-381 | Field F correcto | ⬜ |
| 2.2.4 | Benchmarks hash_performance | > 1000 hashes/segundo | ⬜ |
| 2.2.5 | Collision resistance tests | Ninguna colisión en 1M samples | ⬜ |

**Implementación:**

```rust
// crates/experimental-zk/src/poseidon/gadgets.rs
use ark_bls12_381::Fr;
use ark_relations::r1cs::{ConstraintSystemRef, Variable, SynthesisError};

pub fn poseidon_hash_gadget(
    cs: ConstraintSystemRef<Fr>,
    left: Variable,
    right: Variable,
) -> Result<Variable, SynthesisError> {
    let full_rounds = 8;
    let partial_rounds = 57;
    let alpha = 5;
    
    let mut state = vec![
        cs.new_witness_variable(|| Ok(Fr::from(0u64)))?,
        left,
        right,
    ];
    
    // Full rounds iniciales
    for round in 0..full_rounds / 2 {
        for i in 0..3 {
            let constant = Fr::from(ROUND_CONSTANTS[round][i]);
            state[i] = add_constant(cs.clone(), state[i], constant)?;
        }
        
        for i in 0..3 {
            state[i] = sbox_gadget(cs.clone(), state[i], alpha)?;
        }
        
        state = mds_multiply_gadget(cs.clone(), &state)?;
    }
    
    // Partial rounds
    for round in 0..partial_rounds {
        // ... implementación similar
    }
    
    Ok(state[0])
}
```

#### 2.3 Circuito Merkle Proof ZK

**Descripción:** Implementar circuito R1CS para verificar inclusión en Merkle Tree.
**Criterios de aceptación:**
| ID | Criterio | Target | Estado |
| --- | --- | --- | --- |
| 2.3.1 | `MerkleProofCircuit` implementado | arkworks | ⬜ |
| 2.3.2 | Prove funciona | Genera proof en < 30s | ⬜ |
| 2.3.3 | Verify funciona | Verifica en < 20ms | ⬜ |
| 2.3.4 | Nullifier constraint | poseidon(leaf, secret) == nullifier | ⬜ |
| 2.3.5 | Merkle path constraint | root verificado correctamente | ⬜ |

#### 2.4 Trusted Setup

**Descripción:** Generar claves de prueba para Groth16.
**Criterios de aceptación:**
| ID | Criterio | Consideración | Estado |
| --- | --- | --- | --- |
| 2.4.1 | mkproving_key funciona | Genera proving key | ⬜ |
| 2.4.2 | mkverifying_key funciona | Genera verifying key | ⬜ |
| 2.4.3 | Claves guardadas en zk_keys/ | Secure storage | ⬜ |
| 2.4.4 | No commit en git | `.gitignore` actualizado | ⬜ |
| 2.4.5 | Verificación de integridad | Checksum de claves | ⬜ |

**Script de generación:**

```bash
# scripts/generate_zk_keys.sh
#!/bin/bash
set -e

mkdir -p zk_keys/depth_20

cargo run --release --bin generate_zk_keys \
  -- --depth 20 \
  --output zk_keys/depth_20

chmod 600 zk_keys/depth_20/proving_key.bin
chmod 600 zk_keys/depth_20/verifying_key.bin

sha256sum zk_keys/depth_20/*.bin > zk_keys/depth_20/checksums.txt
```

#### 2.5 Prover y Verifier

**Descripción:** Implementar componentes Prover y Verifier funcionales.
**Criterios de aceptación:**
| ID | Criterio | Target | Estado |
| --- | --- | --- | --- |
| 2.5.1 | `MerkleProver.prove()` funciona | < 30s | ⬜ |
| 2.5.2 | `MerkleVerifier.verify()` funciona | < 20ms | ⬜ |
| 2.5.3 | Proof size < 500 bytes | Bincode serialize | ⬜ |
| 2.5.4 | Tests de integración | End-to-end completo | ⬜ |
| 2.5.5 | Nullifier replay protection | No acepta nullifier usado | ⬜ |

* * *

### Fase 3: Turbine y Optimización (2-3 semanas)

#### 3.1 Estructura Shred

**Descripción:** Implementar estructura Shred inspirada en Solana.
**Criterios de aceptación:**
| ID | Criterio | Target | Estado |
| --- | --- | --- | --- |
| 3.1.1 | `Shred` estructura definida | Con slot, index, type, payload, proof, signature | ⬜ |
| 3.1.2 | `split_block_into_shreds()` funcional | Divide bloque correctamente | ⬜ |
| 3.1.3 | `reconstruct_block()` funcional | Reconstruye bloque desde shreds | ⬜ |
| 3.1.4 | Shred size configurable | 1KB default | ⬜ |
| 3.1.5 | Tests de reconstrucción | 100% recovery rate | ⬜ |

**Implementación:**

```rust
// crates/experimental-turbine/src/shred.rs
use serde::{Serialize, Deserialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shred {
    pub slot: u64,
    pub index: u32,
    pub version: u16,
    pub shred_type: ShredType,
    pub payload: Vec<u8>,
    pub merkle_proof: Vec<[u8; 32]>,
    pub leader_signature: [u8; 64],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ShredType {
    Data,
    Coding,
}
```

#### 3.2 Column Families en RocksDB

**Descripción:** Reorganizar storage usando column families.
**Criterios de aceptación:**
| ID | Criterio | Column Family | Estado |
| --- | --- | --- | --- |
| 3.2.1 | `blocks` CF | Bloques completos | ⬜ |
| 3.2.2 | `shreds` CF | Shreds de datos | ⬜ |
| 3.2.3 | `coding_shreds` CF | Shreds de paridad | ⬜ |
| 3.2.4 | `transactions` CF | Transacciones | ⬜ |
| 3.2.5 | `state` CF | Estado de cuentas | ⬜ |
| 3.2.6 | `nullifiers` CF | Nullifiers ZK | ⬜ |

* * *

## 📋 Checklist Final por Fase

| Fase | Estado | Criterios Aceptados | Bloqueantes |
| --- | --- | --- | --- |
| Fase 0: Preparación | ⬜ | 2/2 | Ninguno |
| Fase 1.1: Bloques formales | ⬜ | 5/5 | Necesario para ZK |
| Fase 1.2: BLAKE3 | ⬜ | 5/5 | Necesario para consistencia |
| Fase 1.3: Gossip validation | ⬜ | 5/5 | Seguridad P2P |
| Fase 1.4: Consensus Engine | ⬜ | 5/5 | Blockchain funcional |
| Fase 2.1: Merkle Tree | ⬜ | 5/5 | Base para ZK |
| Fase 2.2: Poseidon Hash | ⬜ | 5/5 | Compatible con ZK |
| Fase 2.3: Circuito ZK | ⬜ | 5/5 | Core ZK-SNARK |
| Fase 2.4: Trusted Setup | ⬜ | 5/5 | Claves operativas |
| Fase 2.5: Prover/Verifier | ⬜ | 5/5 | Funcional end-to-end |
| Fase 3.1: Shred | ⬜ | 5/5 | Optimización |
| Fase 3.2: Column Families | ⬜ | 6/6 | Storage eficiente |

* * *

## 📝 Consideraciones para Implementación Estable

### Consistencia de Datos

```rust
pub fn save_block_with_snapshot(&self, block: &Block) -> Result<()> {
    let cf = self.columns["blocks"].clone();
    let snapshot = self.db.snapshot();
    
    for tx in &block.transactions {
        if !self.verify_transaction(&tx)? {
            return Err(Error::InvalidTransaction);
        }
    }
    
    for nullifier in &block.nullifiers {
        if self.is_nullifier_used(nullifier)? {
            return Err(Error::DuplicateNullifier);
        }
    }
    
    let key = format!("block:{:010}", block.header.height);
    let value = bincode::serialize(block)?;
    self.db.put_cf(cf, key.as_bytes(), value)?;
    
    for nullifier in &block.nullifiers {
        self.mark_nullifier_used(nullifier)?;
    }
    
    Ok(())
}
```

### Verificación de Hashes

```rust
pub fn verify_blockchain_consistency(&self) -> Result<Vec<String>> {
    let mut errors = Vec::new();
    let last_height = self.get_latest_height()?;
    
    for height in 1..=last_height {
        let block = self.get_block(height)?;
        
        if height > 1 {
            let prev_block = self.get_block(height - 1)?;
            if block.header.prev_hash != prev_block.compute_hash() {
                errors.push(format!("Block {}: prev_hash mismatch", height));
            }
        }
        
        if !self.verify_merkle_root(&block)? {
            errors.push(format!("Block {}: merkle root invalid", height));
        }
    }
    
    Ok(errors)
}
```

### Logging y Observabilidad

```rust
pub struct ZKMetrics {
    pub proof_generation_time: PrometheusHistogram,
    pub proof_verification_time: PrometheusHistogram,
    pub nullifier_replays: PrometheusCounter,
    pub merkle_updates: PrometheusCounter,
}

impl ZKMetrics {
    pub fn new(registry: &prometheus::Registry) -> Self {
        let proof_gen = PrometheusHistogram::new(
            "zk_proof_generation_seconds",
            "Time to generate ZK proof",
        ).unwrap();
        
        let proof_verify = PrometheusHistogram::new(
            "zk_proof_verification_seconds",
            "Time to verify ZK proof",
        ).unwrap();
        
        let nullifier_replay = PrometheusCounter::new(
            "zk_nullifier_replays_total",
            "Total nullifier replay attempts",
        ).unwrap();
        
        Self {
            proof_generation_time: proof_gen,
            proof_verification_time: proof_verify,
            nullifier_replays: nullifier_replay,
            merkle_updates: PrometheusCounter::new(
                "zk_merkle_updates_total",
                "Total Merkle tree updates",
            ).unwrap(),
        }
    }
}
```

* * *

## 📚 Referencias Técnicas

| Tecnología | Enlace |
| --- | --- |
| **arkworks** | [https://arkworks.rs/](https://arkworks.rs/) |
| **Groth16** | [https://docs.rs/ark-groth16](https://docs.rs/ark-groth16) |
| **Poseidon Hash** | [https://www.poseidon-hash.info/](https://www.poseidon-hash.info/) |
| **libp2p** | [https://docs.libp2p.io/](https://docs.libp2p.io/) |
| **Aya eBPF** | [https://aya-rs.dev/](https://aya-rs.dev/) |
| **RocksDB** | [https://github.com/facebook/rocksdb/wiki](https://github.com/facebook/rocksdb/wiki) |
| **Solana Turbine** | [https://solana.com/docs/core/turbine](https://solana.com/docs/core/turbine) |
| **Kata Containers** | [https://katacontainers.io/docs/](https://katacontainers.io/docs/) |

* * *

## 📄 Documentación Académica

1.  **Groth16**: "Succinct Non-Interactive Zero Knowledge" (Jens Groth, 2016)
    *   [https://eprint.iacr.org/2016/260](https://eprint.iacr.org/2016/260)
        
2.  **Poseidon**: "A New Hash Function for ZK Proofs" (Grassi et al., 2019)
    *   [https://eprint.iacr.org/2019/458](https://eprint.iacr.org/2019/458)
        
3.  **Turbine**: "Block Propagation in Solana" (Solana Labs, 2020)
    *   [https://solana.com/turbine-block-propagation.pdf](https://solana.com/turbine-block-propagation.pdf)
        
4.  **Reed-Solomon**: "Erasure Coding" (Plank, 1997)
    *   [https://web.eecs.utk.edu/~jplank/plank/papers/CS-96-348.pdf](https://web.eecs.utk.edu/~jplank/plank/papers/CS-96-348.pdf)
        

* * *

## 🎯 Conclusión

Este proyecto representa una **plataforma de aprendizaje técnico profundo** donde cada feature implementada responde a una pregunta de investigación específica. El resultado final no es una blockchain productiva, sino un **repositorio de conocimiento técnico validado experimentalmente**, con código de referencia, benchmarks comparativos, y documentación de decisiones arquitectónicas (ADRs).

### Próximos Pasos Inmediatos

1.  ✅ Configurar entorno de desarrollo con Rust 1.75+ y nightly
    
2.  ✅ Setup del workspace con crates separadas
    
3.  ⬜ Implementar estructura formal de bloques (Fase 1.1)
    
4.  ⬜ Migrar SHA-256 → BLAKE3 (Fase 1.2)
    
5.  ⬜ Implementar validación temprana en gossipsub (Fase 1.3)
    
6.  ⬜ Implementar máquina de estados del consenso (Fase 1.4)
    
7.  ⬜ Comenzar implementación ZK-SNARK (Fase 2)
    

* * *

**Autor:** Maximiliano A. Paredes (Research Engineer)  
**Fecha de última actualización:** 22 de Diciembre, 2026  
**Proyecto:** ebpf-blockchain (github.com/87maxi/ebpf-blockchain)