# PLAN DE ACCIÓN - Refactorización eBPF Blockchain

**Fecha de inicio:** 16 de diciembre de 2026  
**Duración estimada:** 12 semanas  
**Estado:** Lista para ejecución

---

## RESUMEN EJECUTIVO

Se identificaron **127 hallazgos** en la auditoría:
- 3 Críticos
- 26 Altos  
- 55 Medios
- 53 Bajos

Este plan de acción prioriza la corrección de problemas críticos, seguido de refactorización arquitectónica.

---

## FASE 1: CORRECCIONES CRÍTICAS (Semana 1-2)

### Objetivo: Hacer el sistema seguro para producción

### 1.1. Reemplazar Hash Inseguro ⚠️🔴 **PRIORIDAD MÁXIMA**

**Archivo:** `ebpf-node/ebpf-node/src/config/node.rs`  
**Línea:** 270-278

**Código Actual:**
```rust
pub fn compute_hash(&self) -> String {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&content, &mut hasher);
    format!("0x{:016x}", std::hash::Hasher::finish(&mut hasher))
}
```

**Código Nuevo:**
```rust
pub fn compute_hash(&self) -> String {
    use sha2::{Sha256, Digest};
    
    let content = format!(
        "{}{}{}{}{}{}{}",
        self.height, self.parent_hash, self.proposer, self.timestamp,
        self.transactions.join(","), self.quorum_votes, self.total_validators
    );
    
    let mut hasher = Sha256::new();
    hasher.update(content.as_bytes());
    let hash = hasher.finalize();
    format!("0x{:x}", hash)
}
```

**Verificación:**
```bash
cargo test --lib block::tests::test_compute_hash
# Test debe verificar que hash es SHA-256 (64 hex chars)
```

---

### 1.2. Implementar Validación de Quorum 2/3 ⚠️🔴 **PRIORIDAD MÁXIMA**

**Archivo:** `ebpf-node/ebpf-node/src/p2p/event_loop.rs`

**Código Nuevo (añadir en handle_tx_proposal):**

```rust
/// Verificar si se alcanzó quorum 2/3
fn check_quorum_reached(
    node_state: &NodeState,
    tx_id: &str,
) -> Result<bool, String> {
    // Obtener lista de validadores
    let validators = node_state.validator_peers.lock()
        .map_err(|e| format!("Lock error: {}", e))?;
    
    let total_validators = validators.len() as u64;
    let required_votes = (total_validators * 2 / 3) + 1; // 2/3 + 1 para mayoría
    
    // Contar votos para esta transacción
    let votes_key = format!("votes:{}", tx_id);
    let votes_value = node_state.db.get(votes_key.as_bytes())
        .map_err(|e| format!("DB error: {}", e))?
        .ok_or_else(|| "No votes found".to_string())?;
    
    let vote_count: u64 = bincode::deserialize(&votes_value)
        .map_err(|e| format!("Deserialization error: {}", e))?;
    
    let quorum_reached = vote_count >= required_votes;
    
    if quorum_reached {
        info!(
            event = "quorum_reached",
            tx_id = %tx_id,
            votes = vote_count,
            required = required_votes,
            total_validators = total_validators,
            "Quorum 2/3 achieved"
        );
    }
    
    Ok(quorum_reached)
}

// En handle_tx_proposal, después de procesar todos los votos:
if let Ok(quorum_reached) = check_quorum_reached(&node_state, &tx.id) {
    if quorum_reached {
        // Crear bloque solo si se alcanzó quorum
        let transactions = vec![tx.id.clone()];
        match node_state.create_block(transactions) {
            Ok(block) => {
                info!(
                    event = "block_created",
                    height = block.height,
                    hash = %block.hash,
                    "Block created after quorum"
                );
                BLOCKS_PROPOSED.inc();
            }
            Err(e) => {
                warn!(event = "block_creation_failed", error = %e);
            }
        }
    } else {
        info!(
            event = "quorum_not_reached",
            tx_id = %tx.id,
            "Waiting for more votes"
        );
    }
}
```

**Verificación:**
```rust
#[test]
fn test_quorum_2_3_validation() {
    let validators = vec!["v1", "v2", "v3", "v4", "v5"];
    let total = validators.len() as u64;
    let required = (total * 2 / 3) + 1; // 4 votes needed
    
    assert_eq!(required, 4);
    
    // Test con 3 votes (no quorum)
    assert!(3 < required);
    
    // Test con 4 votes (quorum)
    assert!(4 >= required);
}
```

---

### 1.3. Fijar Signature Handling Inseguro ⚠️🔴 **PRIORIDAD ALTA**

**Archivo:** `ebpf-node/ebpf-node/src/p2p/event_loop.rs`  
**Línea:** 138

**Código Actual:**
```rust
let signature = node_state.signing_key.lock().unwrap().as_ref()
    .map(|sk| sk.sign(vote.to_bytes().as_slice()))
    .unwrap_or_else(|| ed25519_dalek::Signature::from_bytes(&[0u8; 64]));
```

**Código Nuevo:**
```rust
let signing_key = node_state.signing_key.lock()
    .map_err(|e| format!("Lock error: {}", e))?;

let signing_key = signing_key.as_ref()
    .ok_or_else(|| "Signing key not initialized".to_string())?;

let signature = signing_key.sign(vote.to_bytes().as_slice());
```

**Añadir validación:**
```rust
// En handle_signed_vote, verificar que signature no es todos ceros
pub fn is_valid_signature(sig: &ed25519_dalek::Signature) -> bool {
    !sig.to_bytes().iter().all(|&b| b == 0)
}

// En handle_signed_vote:
if !is_valid_signature(&signed_vote.signature) {
    warn!(
        event = "invalid_zero_signature",
        voter = %voter_id,
        tx_id = %tx_id,
        "Rejected vote with zero signature"
    );
    TRANSACTIONS_REJECTED.inc();
    return;
}
```

---

### 1.4. Corregir format_iso_timestamp ⚠️🔴 **PRIORIDAD ALTA**

**Archivo:** `ebpf-node/ebpf-node/src/config/node.rs`

**Código Nuevo:**

Primero, agregar `chrono` a Cargo.toml:
```toml
[dependencies]
chrono = { version = "0.4", features = ["serde"] }
```

Luego en node.rs:
```rust
use chrono::{Utc, DateTime};

pub fn format_iso_timestamp(secs: u64) -> String {
    Utc.timestamp_opt(secs as i64, 0)
        .unwrap()
        .to_rfc3339()
}
```

**Verificación:**
```rust
#[test]
fn test_format_iso_timestamp() {
    let timestamp = 1609459200; // 2021-01-01T00:00:00Z
    let formatted = format_iso_timestamp(timestamp);
    assert!(formatted.contains("2021-01-01"));
    assert!(formatted.contains("T00:00:00"));
}
```

---

### 1.5. Implementar Registro de Claves Ed25519 ⚠️🔴 **PRIORIDAD ALTA**

**Archivo:** `ebpf-node/ebpf-node/src/security/peer_store.rs`

**Código Nuevo:**

```rust
/// Registrar clave pública de un peer (debe llamarse en handshake)
pub fn register_peer_key(
    &self,
    peer_id: PeerId,
    public_key: &[u8],
) -> anyhow::Result<()> {
    if public_key.len() != 32 {
        return Err(anyhow::anyhow!("Invalid public key length: {}", public_key.len()));
    }
    
    let key = format!("verifying_key:{}", peer_id);
    self.db.put(key.as_bytes(), public_key)?;
    
    info!(
        event = "peer_key_registered",
        peer_id = %peer_id,
        "Public key registered for peer"
    );
    
    Ok(())
}

/// Obtener clave pública de un peer
pub fn get_peer_key(&self, peer_id: PeerId) -> Option<Vec<u8>> {
    let key = format!("verifying_key:{}", peer_id);
    self.db.get(key.as_bytes()).ok().flatten()
}
```

**Llamar en handshake libp2p (p2p/event_loop.rs):**

```rust
// En manejador de events de swarm:
if let SwarmEvent::IncomingConnection { .. } | 
   SwarmEvent::OutgoingConnectionSuccess { peer_id, .. } = &event {
    
    if let Some(peer_id) = peer_id {
        // Registrar peer y su clave
        let peer_id_str = peer_id.to_string();
        if let Ok(public_key_bytes) = peer_id.public_key().raw().to_bytes() {
            if let Err(e) = peer_store.register_peer_key(*peer_id, &public_key_bytes) {
                warn!("Failed to register peer key: {}", e);
            }
        }
    }
}
```

---

## FASE 2: REARQUITECTURA HEXAGONAL (Semana 3-8)

### Objetivo: Implementar arquitectura hexagonal con alto aislamiento

### 2.1. Crear Domain Layer (Semana 3-4)

**Estructura:**
```
core/
├── types/
│   ├── block_hash.rs
│   ├── block_height.rs
│   ├── transaction_id.rs
│   ├── peer_id.rs
│   ├── timestamp.rs
│   └── signature.rs
├── blocks/
│   ├── block.rs
│   └── errors.rs
├── transactions/
│   ├── transaction.rs
│   └── errors.rs
├── consensus/
│   ├── vote.rs
│   ├── signed_vote.rs
│   ├── quorum.rs
│   └── slashing.rs
├── security/
│   ├── replay_protection.rs
│   ├── sybil_protection.rs
│   └── eclipse_protection.rs
└── ports/
    ├── block_repository.rs
    ├── transaction_repository.rs
    └── vote_repository.rs
```

**Primer paso:** Crear tipos fuertes
```bash
mkdir -p core/types
# Crear cada tipo según SIMPLIFICACION_ESTRUCTURAS.md
```

**Segundo paso:** Mover entidades a core
```bash
# Mover Block a core/blocks/block.rs
# Mover Transaction a core/transactions/transaction.rs
# Mover Vote, SignedVote a core/consensus/
```

**Tercer paso:** Definir repositorios abstractos
```rust
// core/ports/block_repository.rs
pub trait BlockRepository: Send + Sync {
    fn save(&self, block: &Block) -> Result<(), DomainError>;
    fn get_by_height(&self, height: u64) -> Result<Option<Block>, DomainError>;
    fn latest_height(&self) -> Result<Option<u64>, DomainError>;
}
```

---

### 2.2. Crear Application Layer (Semana 5-6)

**Estructura:**
```
application/
├── services/
│   ├── block_service.rs
│   ├── transaction_service.rs
│   ├── consensus_service.rs
│   └── security_service.rs
├── use_cases/
│   ├── propose_block.rs
│   ├── validate_transaction.rs
│   ├── process_vote.rs
│   └── check_quorum.rs
└── state/
    └── node_state.rs
```

**Ejemplo - ConsensusService:**
```rust
// application/services/consensus_service.rs
use std::sync::Arc;
use crate::core::ports::*;

pub struct ConsensusService {
    block_repo: Arc<dyn BlockRepository>,
    tx_repo: Arc<dyn TransactionRepository>,
    vote_repo: Arc<dyn VoteRepository>,
    security: Arc<SecurityModule>,
}

impl ConsensusService {
    pub async fn propose_block(&self) -> Result<Block, ApplicationError> {
        // 1. Obtener transacciones pendientes
        let transactions = self.tx_repo.get_pending()?;
        
        // 2. Verificar quorum
        if !self.check_quorum(&transactions).await? {
            return Err(ApplicationError::QuorumNotReached);
        }
        
        // 3. Crear bloque
        let block = Block::new(...)?;
        
        // 4. Persistir bloque
        self.block_repo.save(&block)?;
        
        // 5. Broadcast a P2P
        self.broadcast_block(&block).await?;
        
        Ok(block)
    }
}
```

---

### 2.3. Crear Infrastructure Layer (Semana 7-8)

**Estructura:**
```
infrastructure/
├── adapters/
│   ├── api/
│   │   ├── handlers/
│   │   │   ├── health_handler.rs
│   │   │   ├── transaction_handler.rs
│   │   │   └── block_handler.rs
│   │   ├── middleware/
│   │   │   ├── logging.rs
│   │   │   └── metrics.rs
│   │   └── router.rs
│   ├── p2p/
│   │   ├── swarm.rs
│   │   ├── gossip.rs
│   │   └── event_loop.rs
│   ├── ebpf/
│   │   ├── loader.rs
│   │   └── xdp.rs
│   └── db/
│       └── rocksdb_impl.rs
└── ports/
    ├── block_repository_impl.rs
    ├── transaction_repository_impl.rs
    └── vote_repository_impl.rs
```

**Ejemplo - Repository Implementation:**
```rust
// infrastructure/ports/block_repository_impl.rs
use rocksdb::{DB, Options};
use crate::core::ports::BlockRepository;
use crate::core::blocks::Block;
use crate::shared::errors::DomainError;
use bincode;

pub struct RocksDBBlockRepository {
    db: Arc<DB>,
}

impl RocksDBBlockRepository {
    pub fn new(db: Arc<DB>) -> Self {
        Self { db }
    }
}

impl BlockRepository for RocksDBBlockRepository {
    fn save(&self, block: &Block) -> Result<(), DomainError> {
        let key = format!("block:{}", block.height.value());
        let value = bincode::serialize(block)?;
        self.db.put(key.as_bytes(), value)?;
        Ok(())
    }
    
    fn get_by_height(&self, height: u64) -> Result<Option<Block>, DomainError> {
        let key = format!("block:{}", height);
        let value = self.db.get(key.as_bytes())?;
        
        match value {
            Some(bytes) => Ok(Some(bincode::deserialize(&bytes)?)),
            None => Ok(None),
        }
    }
}
```

---

## FASE 3: SIMPLIFICACIÓN Y LIMPIEZA (Semana 9-10)

### 3.1. Simplificar NodeState (Semana 9)

**Antes (18 campos):**
```rust
pub struct NodeState {
    pub start_time: std::time::Instant,
    pub db: Arc<DB>,
    pub peer_store: PeerStore,
    pub replay_protection: ReplayProtection,
    pub sybil_protection: SybilProtection,
    pub eclipse_protection: EclipseProtection,
    pub tx_rpc: mpsc::Sender<Transaction>,
    pub tx_ws: broadcast::Sender<String>,
    pub config: NodeConfig,
    pub local_peer_id: String,
    pub public_key: String,
    pub blocks_proposed: u64,        // ← Inmemoria
    pub transactions_processed: u64, // ← Inmemoria
    pub hot_reload_manager: Arc<...>, // ← dead_code
    pub proposer_rotation_index: Arc<Mutex<u64>>,
    pub validator_peers: Arc<Mutex<Vec<String>>>,
    pub signing_key: Arc<Mutex<Option<ed25519_dalek::SigningKey>>>,
    pub verifying_key: Arc<ed25519_dalek::VerifyingKey>,
}
```

**Después (6 campos):**
```rust
pub struct NodeState {
    pub config: Arc<NodeConfig>,
    pub identity: NodeIdentity,
    pub db: Arc<dyn BlockRepository + TransactionRepository + VoteRepository>,
    pub security: Arc<SecurityModule>,
    pub tx_rpc: mpsc::Sender<Transaction>,
    pub tx_ws: broadcast::Sender<NodeEvent>,
}
```

---

### 3.2. Corregir Métricas Prometheus (Semana 9-10)

**Revisar y corregir todos los tipos de métricas:**

```rust
// CORRECTO - Contadores para totales
pub static ref XDP_PACKETS_PROCESSED: IntCounter = register_int_counter!(
    "ebpf_node_xdp_packets_processed_total",
    "Total number of packets processed"
).unwrap();

pub static ref BLOCKS_PROPOSED: IntCounter = register_int_counter!(
    "ebpf_node_blocks_proposed_total",
    "Total number of blocks proposed"
).unwrap();

// CORRECTO - Gages para estados actuales
pub static ref XDP_BLACKLIST_SIZE: IntGauge = register_int_gauge!(
    "ebpf_node_xdp_blacklist_size",
    "Current size of the XDP blacklist"
).unwrap();

pub static ref PEERS_CONNECTED: IntGauge = register_int_gauge!(
    "ebpf_node_peers_connected",
    "Current number of connected peers"
).unwrap();

// CORRECTO - Histograms para distribuciones
pub static ref NETWORK_LATENCY: Histogram = register_histogram!(
    "ebpf_node_network_latency_seconds",
    "Network latency distribution"
).unwrap();
```

---

### 3.3. Limpiar Documentación (Semana 10)

**Eliminar documentación obsoleta:**

```bash
# Script de limpieza
./scripts/cleanup-docs.sh

# Manual
# 1. Eliminar comentarios "TODO verifier"
# 2. Eliminar comentarios "TAREA X.Y"
# 3. Unificar README.md (<200 líneas)
# 4. Eliminar duplicados
# 5. Actualizar referencias
```

**Documentación a mantener:**
- README.md (simplificado)
- AUDITORIA_COMPLETA.md (ya creado)
- REARQUITECTURA_HEXAGONAL.md (ya creado)
- SIMPLIFICACION_ESTRUCTURAS.md (ya creado)
- Plan de este documento

**Documentación a eliminar:**
- Home.md (redundante)
- Comentarios TAREA X.Y en código
- Comentarios "TODO verifier" (con corrección, son obsoletos)
- Secciones duplicadas en README

---

## FASE 4: TESTS Y VERIFICACIÓN (Semana 11-12)

### 4.1. Organizar Tests (Semana 11)

**Estructura:**
```
tests/
├── unit/
│   ├── blocks/
│   │   └── test_block.rs
│   ├── consensus/
│   │   ├── test_quorum.rs
│   │   └── test_vote.rs
│   ├── security/
│   │   ├── test_replay.rs
│   │   └── test_sybil.rs
│   └── types/
│       └── test_block_hash.rs
├── integration/
│   ├── test_consensus.rs
│   ├── test_p2p.rs
│   └── test_api.rs
└── mod.rs
```

**Ejemplo de test unitario:**
```rust
// tests/unit/blocks/test_block.rs
use crate::core::blocks::Block;
use crate::core::types::{BlockHash, BlockHeight, PeerId, TransactionId, Timestamp};

#[test]
fn test_block_hash_is_sha256() {
    let block = Block::new(
        BlockHeight::new(1),
        BlockHash::from([0u8; 32]),
        PeerId::new(...),
        vec![],
        Timestamp::now(),
    ).unwrap();
    
    // Verificar que hash es 64 hex chars (SHA-256)
    assert_eq!(block.hash.to_hex().len(), 64);
    
    // Verificar que hash es determinista
    let block2 = Block::new(
        BlockHeight::new(1),
        BlockHash::from([0u8; 32]),
        PeerId::new(...),
        vec![],
        Timestamp::now(),
    ).unwrap();
    
    assert_eq!(block.hash, block2.hash);
}

#[test]
fn test_quorum_calculation() {
    // 5 validators, need 4 votes (2/3 + 1)
    let validators = 5u64;
    let required = (validators * 2 / 3) + 1;
    assert_eq!(required, 4);
    
    // 3 votes is not enough
    assert!(3 < required);
    
    // 4 votes is enough
    assert!(4 >= required);
}
```

---

### 4.2. Verificación Final (Semana 12)

**Checklist:**

```bash
# 1. Compilación sin warnings
cargo clippy -- -D warnings
# [ ] No warnings

# 2. Tests passing
cargo test --all
# [ ] 100% tests passing

# 3. Coverage > 70%
cargo test --all --coverage
# [ ] Coverage > 70%

# 4. No dead_code
cargo doc --no-deps
# [ ] No dead_code warnings

# 5. No unwrap en path crítico
grep -r "\.unwrap()" src/ | grep -v "test"
# [ ] 0 results (en path crítico)

# 6. Documentation updated
ls -la docs/
# [ ] All docs up to date

# 7. CI/CD passes
# [ ] GitHub Actions green
```

---

## METRICS DE PROGRESO

| Fase | Semanas | Tareas | Estado |
|------|---------|--------|--------|
| 1. Críticas | 1-2 | 5 correcciones | 🟡 Pendiente |
| 2. Arquitectura | 3-8 | 3 capas hexagonales | ⚪ Pendiente |
| 3. Simplificación | 9-10 | 3 simplificaciones | ⚪ Pendiente |
| 4. Tests | 11-12 | 2 verificaciones | ⚪ Pendiente |

---

## RIESGOS Y MITIGACIONES

| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Bloqueo en eBPF verifier | Media | Alto | Documentar workaround, usar perf_event |
| Breaking changes en libp2p | Baja | Medio | Versionar claramente, tests de integración |
| Pérdida de funcionalidad | Media | Alto | Tests exhaustivos antes de cada merge |
| Time overrun | Alta | Medio | Priorizar críticas, posponer opcional |

---

## RECURSOS NECESARIOS

### Humanos
- 1 Senior Rust Developer (time full)
- 1 DevOps Engineer (part-time, para eBPF)
- 1 QA Engineer (part-time, para tests)

### Herramientas
- Rust toolchain (nightly para eBPF)
- Cargo, clippy, rustfmt
- Docker (para tests de eBPF)
- LXC/LXD (para tests de networking)

### Infraestructura
- Máquina con kernel moderno (5.10+) para eBPF
- Mínimo 16GB RAM para compilación
- Acceso a CI/CD (GitHub Actions)

---

## LÍNEA DE TIEMPO

```
Semana 1-2: FASE 1 - Correcciones Críticas
├── Week 1: DefaultHasher → SHA256, Quorum 2/3
├── Week 2: Signature handling, format_iso_timestamp, Ed25519 keys

Semana 3-8: FASE 2 - Arquitectura Hexagonal
├── Week 3-4: Domain Layer (core/)
├── Week 5-6: Application Layer (services/)
├── Week 7-8: Infrastructure Layer (adapters/)

Semana 9-10: FASE 3 - Simplificación
├── Week 9: NodeState simplificado, métricas corregidas
├── Week 10: Documentación limpia, dead code eliminado

Semana 11-12: FASE 4 - Tests
├── Week 11: Tests unitarios organizados
└── Week 12: Verificación final, CI/CD green
```

---

## CONCLUSIONES

Este plan de acción transforma el sistema eBPF Blockchain de:

**Antes:**
- Código monolítico (main.rs de 455 líneas)
- Hash inseguro (DefaultHasher)
- Consensus incompleto (sin quorum 2/3)
- Documentación obsoleta (127 hallazgos)
- Estructuras complejas (String para todo)

**Después:**
- Arquitectura hexagonal (alto aislamiento)
- Hash criptográfico (SHA-256)
- Consensus completo (quorum 2/3 + Ed25519)
- Documentación actualizada y mínima
- Estructuras simples (tipos fuertes)

**Resultado:** Sistema listo para producción, mantenible, y escalable.

---

**Próximo paso inmediato:** Comenzar Fase 1 (correcciones críticas)

**Contacto:** Equipo de Desarrollo  
**Revisión:** Semanal cada viernes
