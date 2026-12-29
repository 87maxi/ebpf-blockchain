# 🗺️ Plan de Implementación Roadmap v2 - eBPF Blockchain

**Fecha:** 29 de diciembre de 2026  
**Checkpoint:** CP-PLAN-ROADMAP2-20261229  
**Estado:** ✅ PLAN GENERADO - BASADO EN AUDITORÍA ROADMAP_REFACTOR_2.md

---

## 📋 Resumen Ejecutivo

Basado en el ROADMAP_REFACTOR_2.md y la auditoría del código actual, se identificaron **16 hallazgos críticos**. De estos, **10 ya fueron implementados** en fases anteriores, mientras que **6 requieren implementación**:

| Prioridad | Hallazgo | Estado | Fase |
|-----------|----------|--------|------|
| 🔴 1 | Paths del sistema hardcodeados (rsync) | ✅ IMPLEMENTADO | Completado |
| 🟠 2 | FHE incompleto/placeholder | 🔴 PENDIENTE | Fase 4 |
| 🟠 3 | Nombres de variables de entorno ambiguos | 🟡 PENDIENTE | Fase 4 |
| 🟡 4 | NodeState sin descomponer completamente | 🟡 PENDIENTE | Fase 3 |
| 🟡 5 | Sets vs Vecs para validators | 🟡 PENDIENTE | Fase 2 |
| 🟢 6 | Métricas duplicadas | 🟢 BAJA | Fase 4 |

---

## 🔍 Estado Actual vs ROADMAP

### ✅ Completado en Fases Anteriores

1. **Paths del Sistema (Issue #1)**
   - `get_data_dir(config)` - Configurable PathBuf
   - `get_hostname_safe()` - Multi-fuente fallback
   - Sin symlinks privilegiados
   - Sin rsync dependency

2. **Optimización O(N) → O(K) (Issue #3)**
   - `prefix_count()` helper en rocksdb.rs
   - `check_quorum_encrypted()` usa Prefix Seek
   - Mejora: 1000x-2000x

3. **Serialización O(M) → O(1) (Issue #4)**
   - `slashing_count:{id}` contador separado
   - `WriteBatch` atómico
   - `is_slashed()` O(1) con counter

4. **Concurrencia Lock-Free (Issue #8)**
   - `AtomicU64` para counters
   - `RwLock` para validator_peers
   - `signing_key` sin Option/Mutex

5. **Tipos Fuertes (Fase 1)**
   - `ValidatorId`, `BlockHash`, `TxId`
   - Elimina confusiones de tipos

---

### 🔴 Pendiente de Implementación

#### Issue #2: FHE (Fully Homomorphic Encryption) Incompleto

**Problema actual:**
```rust
// p2p/fhe_consensus.rs
fn verify_quorum_2_3(&self, vote: &Vote, node_state: &NodeState) -> bool {
    let validators = node_state.validator_peers.read().unwrap();
    let total_validators = validators.len();

    let required_quorum = (total_validators as f64 * 2.0 / 3.0).ceil() as usize;

    let current_votes = 1; // ❌ PLACEHOLDER - no implementación real
    current_votes >= required_quorum
}
```

**Impacto:** FHE se declara pero no funciona realmente. Es un placeholder sin validación real de quórum.

---

#### Issue #9: Variables de Entorno Ambiguas

**Problema actual:**
```rust
// config/node.rs
METRICS_FALLBACK_PORT_SEQUENCE,   // "Sequence" innecesario
RPC_FALLBACK_PORT_SEQUENCE,       // "Sequence" innecesario
CONNECTION_RETRY_INTERVAL_SECS,   // "SECS" redundante
EBPF_IFACE,                         // Abreviatura confusa
XDP_MODE,                           // Muy breve
EBPF_MEMLOCK_KB,                  // "KB" innecesario
```

**Recomendaciones del ROADMAP:**
```rust
METRICS_FALLBACK_PORTS,          // Más descriptivo
RPC_FALLBACK_PORTS,              // Más descriptivo
CONNECTION_RETRY_INTERVAL,       // SECS implícito en tipo
EBPF_NETWORK_INTERFACE,          // Descriptivo completo
XDP_ATTACH_MODE,                 // Descriptivo
EBPF_MEMLOCK_LIMIT,              // Más genérico
```

---

#### Issue #4: NodeState sin Descomponer Completamente

**Problema actual:**
```rust
// config/state/node_state.rs - 19 campos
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
    pub local_peer_id: ValidatorId,
    pub validator_peers: Arc<RwLock<Vec<ValidatorId>>>,
    pub blocks_proposed: AtomicU64,
    pub transactions_processed: AtomicU64,
    pub hot_reload_manager: Arc<EbpfHotReloadManager>,
    pub proposer_rotation_index: AtomicU64,
    pub signing_key: Arc<SigningKey>,
    pub verifying_key: Arc<VerifyingKey>,
    pub fhe_consensus: Arc<Mutex<FHEConsensus>>,
}
```

**Problema:** TODO comment dice "esto será reemplazado por NodeContext" pero aún existe.

---

#### Issue #5: Sets vs Vecs para Validators

**Problema actual:**
```rust
pub validator_peers: Arc<RwLock<Vec<ValidatorId>>>,

pub fn register_validator(&self, peer_id: ValidatorId) {
    let mut validators = self.validator_peers.write().unwrap();
    if !validators.contains(&peer_id) {  // ❌ O(N) búsqueda lineal
        validators.push(peer_id);
    }
}

pub fn is_validator(&self, peer_id: &ValidatorId) -> bool {
    let validators = self.validator_peers.read().unwrap();
    validators.contains(peer_id)  // ❌ O(N)
}
```

**Recomendación:** Usar `HashSet<ValidatorId>` para O(1) búsqueda.

---

#### Issue #6: Métricas Duplicadas

**Problema actual:**
```rust
// metrics/prometheus.rs - Métricas explícitas
pub static BLOCKS_PROPOSED: Gauge = ...;

// config/state/node_state.rs - Métricas implícitas  
pub blocks_proposed: AtomicU64,
```

**Impacto:** Dos fuentes de verdad para métricas.

---

## 🎯 Plan de Implementación por Fases

### FASE 1: Completeness del Sistema FHE (Prioridad Crítica)

#### Objetivos
1. Implementar validación real de quórum FHE
2. Eliminar placeholders y comments TODO
3. Integrar FHE con consenso PoS real

#### Archivos a Modificar
- `src/p2p/fhe_consensus.rs`
- `src/p2p/consensus/engine.rs`
- `src/crypto/fhe.rs`

#### Criterios de Aceptación
- [ ] `verify_quorum_2_3()` implementa lógica real
- [ ] No hay placeholders (current_votes = 1)
- [ ] Tests unitarios validan quórum real
- [ ] Integration tests en entorno multi-nodo

---

### FASE 2: Nomenclatura de Variables de Entorno

#### Objetivos
1. Renombrar variables de entorno a nombres descriptivos
2. Actualizar documentación
3. Mantener compatibilidad backward

#### Archivos a Modificar
- `src/config/constants.rs`
- `src/config/node.rs`
- `.env.example`
- `docs/`

#### Criterios de Aceptación
- [ ] Todas las variables tienen nombres descriptivos
- [ ] Sin abreviaturas confusas
- [ ] Documentación actualizada
- [ ] Tests actualizados

---

### FASE 3: Descomposición de NodeState

#### Objetivos
1. Reemplazar NodeState con NodeContext completamente
2. Separar responsabilidades en servicios especializados
3. Eliminar TODO comment

#### Archivos a Modificar
- `src/config/context.rs`
- `src/main.rs`
- `src/config/state/mod.rs`

#### Criterios de Aceptación
- [ ] NodeState eliminado completamente
- [ ] NodeContext con 6 servicios especializados
- [ ] Cada servicio ≤8 campos
- [ ] Tests unitarios independientes

---

### FASE 4: Optimización de HashSet para Validators

#### Objetivos
1. Reemplazar `Vec<ValidatorId>` con `HashSet<ValidatorId>`
2. Actualizar todos los métodos de uso
3. Mejorar performance de búsqueda

#### Archivos a Modificar
- `src/config/state/node_state.rs`
- `src/config/services/consensus.rs`
- `src/p2p/`

#### Criterios de Aceptación
- [ ] `HashSet` en lugar de `Vec`
- [ ] `register_validator()` O(1) con insert()
- [ ] `is_validator()` O(1) con contains()
- [ ] Benchmarks muestran mejora

---

### FASE 5: Unificación de Métricas

#### Objetivos
1. Consolidar métricas en una sola fuente de verdad
2. Eliminar duplicación entre `NodeMetrics` y Prometheus
3. Actualizar consumo de métricas

#### Archivos a Modificar
- `src/metrics/prometheus.rs`
- `src/config/services/metrics.rs`
- `src/api/metrics.rs`

#### Criterios de Aceptación
- [ ] Una sola fuente de verdad para métricas
- [ ] Prometheus sincronizado con NodeMetrics
- [ ] Tests de consistencia

---

## 📊 Priorización Jerárquica

```
Fase 1 (FHE Completeness) ─┐
Fase 2 (Nomenclatura) ─────┤ Dependencias
Fase 3 (NodeState) ────────┤
Fase 4 (HashSet) ──────────┘
Fase 5 (Métricas)
```

**Orden recomendado:** 1 → 4 → 2 → 3 → 5

---

## 🔧 Detalles de Implementación

### FASE 1: FHE Completeness

#### Problema Actual
```rust
fn verify_quorum_2_3(&self, vote: &Vote, node_state: &NodeState) -> bool {
    let current_votes = 1; // PLACEHOLDER
    current_votes >= required_quorum
}
```

#### Solución Propuesta
```rust
fn verify_quorum_2_3(&self, vote: &Vote, node_state: &NodeState) -> bool {
    let validators = node_state.validator_peers.read().unwrap();
    let total_validators = validators.len();
    
    if total_validators == 0 {
        return false;
    }
    
    let required_quorum = (total_validators as f64 * 2.0 / 3.0).ceil() as usize;
    
    // Real quorum verification: count encrypted votes for this transaction
    let vote_key_prefix = format!("encrypted_vote:{}:", vote.tx_id.as_str());
    let vote_count = rocksdb::prefix_count(&node_state.db, &vote_key_prefix)
        .unwrap_or(0);
    
    info!(
        event = "quorum_verification",
        total_validators,
        required_quorum,
        current_votes = vote_count,
        "FHE quorum check"
    );
    
    vote_count >= required_quorum
}
```

**Beneficios:**
- Real verification, no placeholder
- Usa prefix_count (O(K) ya implementado)
- Consistencia con `check_quorum_encrypted()`

---

### FASE 2: Nomenclatura

#### Cambio Propuesto
```rust
// ANTES
pub const METRICS_FALLBACK_PORT_SEQUENCE: &[u16] = &[9090, 9091, 9092, 9093];
pub const CONNECTION_RETRY_INTERVAL_SECS: u64 = 30;
pub const EBPF_IFACE: &str = "EBPF_IFACE";

// DESPUÉS
pub const METRICS_FALLBACK_PORTS: &[u16] = &[9090, 9091, 9092, 9093];
pub const CONNECTION_RETRY_INTERVAL: u64 = 30;  // u64 ya implica seconds
pub const EBPF_NETWORK_INTERFACE: &str = "EBPF_NETWORK_INTERFACE";
```

**Variables a Renombrar:**
| Actual | Nueva | Razón |
|--------|-------|-------|
| `*_SEQUENCE` | `*_PORTS` | Más descriptivo |
| `*_SECS` | `*_INTERVAL` | SECS redundante |
| `*_KB` | `*_LIMIT` | Más genérico |
| `*_IFACE` | `*_NETWORK_INTERFACE` | Completo |
| `*_MODE` | `*_MODE` → `*_ATTACH_MODE` | Más específico |

---

### FASE 3: NodeState → NodeContext

#### Estructura Propuesta
```rust
// config/context.rs
pub struct NodeContext {
    pub config: Arc<NodeConfig>,
    pub identity: Arc<NodeIdentity>,
    pub storage: Arc<BlockStorage>,
    pub security: Arc<SecurityServices>,
    pub consensus: Arc<ConsensusCoordinator>,
    pub metrics: Arc<NodeMetrics>,
    pub communication: Arc<CommunicationChannels>,
}

// services/identity.rs
pub struct NodeIdentity {
    pub peer_id: ValidatorId,
    pub signing_key: Arc<SigningKey>,
    pub verifying_key: Arc<VerifyingKey>,
}

// services/storage.rs
pub struct BlockStorage {
    db: Arc<DB>,
    latest_height: AtomicU64,
    last_block_hash: RwLock<Option<BlockHash>>,
}

// services/security.rs
pub struct SecurityServices {
    pub peer_store: PeerStore,
    pub replay_protection: ReplayProtection,
    pub sybil_protection: SybilProtection,
    pub eclipse_protection: EclipseProtection,
}

// services/consensus.rs
pub struct ConsensusCoordinator {
    validator_peers: Arc<RwLock<HashSet<ValidatorId>>>,
    proposer_rotation_index: AtomicU64,
    fhe_consensus: Arc<Mutex<FHEConsensus>>,
}

// services/metrics.rs
pub struct NodeMetrics {
    pub blocks_proposed: AtomicU64,
    pub transactions_processed: AtomicU64,
}

// services/communication.rs
pub struct CommunicationChannels {
    pub tx_rpc: mpsc::Sender<Transaction>,
    pub tx_ws: broadcast::Sender<String>,
}
```

---

### FASE 4: Vec → HashSet

#### Cambio Propuesto
```rust
// ANTES
pub struct NodeState {
    pub validator_peers: Arc<RwLock<Vec<ValidatorId>>>,
}

pub fn register_validator(&self, peer_id: ValidatorId) {
    let mut validators = self.validator_peers.write().unwrap();
    if !validators.contains(&peer_id) {
        validators.push(peer_id);
    }
}

// DESPUÉS
use std::collections::HashSet;

pub struct NodeState {
    pub validator_peers: Arc<RwLock<HashSet<ValidatorId>>>,
}

pub fn register_validator(&self, peer_id: ValidatorId) {
    self.validator_peers.write().unwrap().insert(peer_id);
    // O(1), no necesita contains check
}

pub fn is_validator(&self, peer_id: &ValidatorId) -> bool {
    self.validator_peers.read().unwrap().contains(peer_id)
}

pub fn get_validator_count(&self) -> usize {
    self.validator_peers.read().unwrap().len()
}

pub fn get_all_validators(&self) -> Vec<ValidatorId> {
    self.validator_peers.read().unwrap().iter().cloned().collect()
}
```

**Beneficios:**
- O(1) vs O(N) para operaciones
- Semántica correcta (set de unique validators)
- Menos código (no necesita contains check)

---

## 📝 Commits Descriptivos Sugeridos

### Commit 1: Implementar FHE Quorum Real

```bash
feat(fhe): implementar validación real de quórum para FHE consensus

Problema identificado:
- verify_quorum_2_3() usaba current_votes = 1 (placeholder)
- FHE se declaraba pero no implementaba lógica real
- Consenso PoS con FHE no funcionaba correctamente

Solución implementada:
- Verificación real de quórum usando prefix_count()
- Conteo de votos encriptados por transacción
- Integración con RocksDB O(K) optimization
- Logs detallados de verificación

Código nuevo:
fn verify_quorum_2_3(&self, vote: &Vote, node_state: &NodeState) -> bool {
    let required_quorum = (total_validators as f64 * 2.0 / 3.0).ceil() as usize;
    let vote_count = prefix_count(&db, &vote_key_prefix)?;
    vote_count >= required_quorum
}

Funcionalidades afectadas:
- p2p/fhe_consensus.rs: verify_quorum_2_3()
- p2p/fhe_consensus.rs: handle_fhe_consensus_round()
- p2p/consensus/engine.rs: integración FHE-PoS

Impacto:
- FHE funciona correctamente, no es placeholder
- Quorum verification precisa (2/3 de validators)
- Consenso seguro con votos encriptados

Bloqueadores eliminados:
- FHE incomplete bloqueaba feature flag
- Tests de FHE no podían validar quórum real

Cierre: FASE-1-FHE-COMPLETEMENTE
```

### Commit 2: Optimizar Validators con HashSet

```bash
perf(consensus): reemplazar Vec con HashSet para validators O(1)

Problema identificado:
- validator_peers: Arc<RwLock<Vec<ValidatorId>>>
- register_validator(): O(N) busca contains + push
- is_validator(): O(N) busca linear
- Con 100 validators: 100 comparaciones por operación

Solución implementada:
- validator_peers: Arc<RwLock<HashSet<ValidatorId>>>
- insert() de HashSet: O(1) promedio
- contains() de HashSet: O(1) promedio
- Eliminada lógica de contains check manual

Benchmarks esperados:
- 100 validators: 100ns → 10ns (10x)
- 1000 validators: 1000ns → 10ns (100x)
- Memory: similar (HashSet overhead < 10%)

Funcionalidades afectadas:
- config/state/node_state.rs: NodeState struct
- config/state/node_state.rs: register_validator()
- config/state/node_state.rs: is_validator()
- p2p/fhe_consensus.rs: quorum verification

Cierre: FASE-2-HASHSET-OPTIMIZATION
```

---

## ✅ Checklist de Validación por Fase

### Fase 1 Checklist (FHE Completeness)
```
[ ] verify_quorum_2_3() sin placeholders
[ ] No hay comments TODO en FHE
[ ] Tests unitarios FHE pasan
[ ] Integration tests multi-nodo
[ ] Documentation actualizada
```

### Fase 2 Checklist (Nomenclatura)
```
[ ] Todas las variables renombradas
[ ] .env.example actualizado
[ ] Tests actualizados
[ ] Documentation actualizada
[ ] Backward compatibility maintained
```

### Fase 3 Checklist (NodeState Descomposición)
```
[ ] NodeState eliminado
[ ] NodeContext creado con 6 servicios
[ ] Cada servicio ≤8 campos
[ ] Tests unitarios por servicio
[ ] main.rs actualizado
```

### Fase 4 Checklist (HashSet Optimization)
```
[ ] HashSet en lugar de Vec
[ ] register_validator() O(1)
[ ] is_validator() O(1)
[ ] Benchmarks ejecutados
[ ] Performance documentation
```

### Fase 5 Checklist (Metrics Unification)
```
[ ] Una sola fuente de verdad
[ ] Prometheus sincronizado
[ ] Tests de consistencia
[ ] API documentation
```

---

**Checkpoint ID:** CP-PLAN-ROADMAP2-20261229  
**Estado:** ✅ PLAN GENERADO BASADO EN AUDITORÍA  
**Siguiente:** Ejecutar implementaciones secuencialmente
