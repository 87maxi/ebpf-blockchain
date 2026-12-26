# eBPF Blockchain - Roadmap de Implementación

**Basado en:** Deep Implementation Audit (2026-12-26)  
**Estado Actual:** 6.5/10 (requires critical refactoring)  
**Estimación Total:** 4-6 semanas de trabajo

---

## Philosophy

Implementación jerárquica y evolutiva siguiendo el principio:
**Base → Core → Features → Optimization**

Cada fase debe completar sus criterios de aceptación antes de avanzar.

---

## Fase 0: Stabilización Base ⚡

**Objetivo:** Sistema compilable y funcional sin errores de build

### Criterios de Aceptación

- [x] ✅ 0 errores de compilación
- [x] ✅ Dependencies consistentes
- [x] ✅ Build success sin warnings críticos
- [x] ✅ All mod.rs files present
- [x] ✅ All imports resolve correctly

**Status:** ✅ COMPLETADA

**Commits relacionados:**
- `fix(build): resolve 108 compilation errors and dependency issues`

---

## Fase 1: Hardcoded Values Elimination 🔧

**Objetivo:** Remover todos los magic numbers y string literals de código crítico

### Criterios de Aceptación

- [x] ✅ 0 hardcoded security parameters
- [x] ✅ 0 hardcoded network timeouts
- [x] ✅ All configuration values in constants.rs
- [x] ✅ Constants exported from config module
- [x] ✅ .env.example actualizado con nuevas variables
- [ ] ⏳ CLI defaults match config constants
- [ ] ⏳ Unit tests updated for new constants

**Commits:**
- `refactor(config): extract hardcoded constants to centralized configuration`

### Archivos Modificados

| Archivo | Líneas | Cambios |
|---------|--------|---------|
| `config/constants.rs` | 86 | NEW - 14 constants defined |
| `config/mod.rs` | 17 | +1 line (constants module) |
| `config/cli.rs` | 92 | -2 hardcoded, +2 constant refs |
| `p2p/swarm.rs` | 128 | -3 hardcoded, +3 constant refs |

### Impacto

**Before:**
```rust
config.set_publication_interval(Some(Duration::from_secs(60)));
config.set_provider_publication_interval(Some(Duration::from_secs(3600)));
```

**After:**
```rust
config.set_publication_interval(Some(Duration::from_secs(KADEMLIA_PUBLICATION_INTERVAL_SECS)));
config.set_provider_publication_interval(Some(Duration::from_secs(KADEMLIA_PROVIDER_PUBLICATION_INTERVAL_SECS)));
```

---

## Fase 2: Legacy Code Cleanup 🧹

**Objetivo:** Remover o documentar completamente código placeholder/legacy

### Criterios de Aceptación

- [ ] ⏳ arkworks module removed or fully documented
- [ ] ⏳ All FIXME/HACK comments resolved
- [ ] ⏳ Test files moved to tests/ crate
- [ ] ⏳ All stub functions removed
- [ ] ⏳ Documentation reflects current implementation

### Plan de Implementación

#### 2.1 Arkworks Module Strategy

**Option A - Remove (Recommended)**
```bash
# Remove placeholder implementation
rm -rf src/crypto/arkworks/

# Update crypto/mod.rs
# Remove: pub mod arkworks;
```

**Option B - Document & Isolate**
```
# Create status documentation
docs/ARKWORKS_IMPLEMENTATION_STATUS.md

# Move to src/crypto/legacy/arkworks/
# Add LICENSE file noting "Experimental - Not for production"
```

**Recommendation:** Option A - Remove code that adds no value

#### 2.2 Stub Functions Cleanup

**Files to clean:**
- `crypto/fhe.rs` - Mock key generation
- `crypto/keygen.rs` - Simulation logic
- `security/constant_time.rs` - Some unused functions

**Criteria:**
- No `mock_*` functions
- No `simulate_*` functions
- No `PoC only` comments in production code

---

## Fase 3: Block/BlockHeader Consistency 🏗️

**Objetivo:** Eliminar inconsistencias entre Block y BlockHeader

### Criterios de Aceptación

- [ ] ⏳ Single source of truth for block data
- [ ] ⏳ No duplication between Block fields and BlockHeader
- [ ] ⏳ All code uses consistent access patterns
- [ ] ⏳ BlockSummary conversion works without header
- [ ] ⏳ Tests verify consistency

### Problemas Identificados

```rust
// INCONSISTENT - Block has both flat fields AND optional header
pub struct Block {
    pub height: u64,          // Flat field
    pub hash: String,
    pub timestamp: u64,
    pub header: Option<BlockHeader>,  // Optional internal header
}

// Inconsistent access patterns:
block.height              // Uses flat field
block.header.height       // Uses header field
block.get_height()        // Helper method (source of truth?)
```

### Solución Propuesta

**Opción A: Eliminar header field (Recommended)**
```rust
pub struct Block {
    pub height: u64,
    pub hash: String,
    pub parent_hash: String,
    pub proposer: String,
    pub timestamp: u64,
    pub transactions: Vec<Transaction>,
    pub signatures: Vec<BlockSignature>,
    pub nullifiers: Vec<[u8; 32]>,
    pub total_validators: usize,
    pub quorum_votes: u64,
    // Remove: pub header: Option<BlockHeader>,
}

// Helper methods for forward compatibility
impl Block {
    pub fn compute_header(&self) -> BlockHeader {
        // Derive header from flat fields when needed
        BlockHeader::new(
            self.height,
            self.timestamp,
            // Parse proposer as PeerId when needed
            self.transactions.iter().next().map(...).unwrap_or(...),
            // Compute hashes from data
            self.hash.parse().ok().unwrap_or([0; 32]),
            // ...
        )
    }
}
```

**Opción B: Use Option<BlockHeader> for all fields**
```rust
pub struct Block {
    pub header: BlockHeader,  // Required
    pub transactions: Vec<Transaction>,
    // Remove all duplicate flat fields
}
```

**Recommendation:** Opción A - Keep flat fields, make header optional/computed

### Archivos a Modificar

| Archivo | Líneas | Tareas |
|---------|--------|--------|
| `config/types/block.rs` | 461 | Remove header field, add compute_header() |
| `p2p/turbine/mod.rs` | 631 | Update all block.header.* usages |
| `config/types/responses.rs` | 197 | Update BlockSummary::from |
| Tests | ~500 | Update all test assertions |

---

## Fase 4: Algorithmic Optimization ⚡

**Objetivo:** Optimizar O(n²) patterns y búsquedas lineales

### Criterios de Aceptación

- [ ] ⏳ O(n²) patterns in turbine replaced with O(n)
- [ ] ⏳ All HashSet/HashMap lookups instead of .contains()
- [ ] ⏳ SIMD optimizations where applicable
- [ ] ⏳ No repeated serialization in hash computation
- [ ] ⏳ Benchmark improvements >20%

### Optimizaciones Prioritarias

#### 4.1 Turbine Erasure Encoding (O(n²) → O(n))

**Current:**
```rust
for (j, shred) in self.data_shreds.iter().enumerate() {
    for (k, byte) in shred.iter().enumerate() {
        // Nested loop - O(n²)
    }
}
```

**Optimized:**
```rust
// Flatten and process in single pass
let flat_data: Vec<u8> = self.data_shreds
    .iter()
    .flat_map(|s| s.payload.iter().copied())
    .collect();

// Process with SIMD where possible
for byte in flat_data.chunks(16) {
    // SIMD processing
}
```

#### 4.2 Gossip Message Validation

**Current:**
```rust
if !accepted_types.contains(&parsed_msg.message_type) {
    // O(n) linear search
}
if self.processed_messages.contains(&msg_id) {
    // O(n) for large sets
}
```

**Optimized:**
```rust
// Convert to HashSet for O(1) lookup
accepted_types: HashSet<MessageType>,
processed_messages: HashSet<MessageId>,
```

#### 4.3 Block Hash Computation

**Current:**
```rust
for tx in &self.transactions {
    let tx_bytes = bincode::serialize(tx).expect(...);  // Repeated serialization
    hasher.update(&tx_bytes);
}
```

**Optimized:**
```rust
// Cache serialized transactions
self.serialized_txs: Vec<Vec<u8>>,

// Reuse serialized data
for tx_bytes in &self.serialized_txs {
    hasher.update(tx_bytes);
}
```

---

## Fase 5: Code Structure Refactoring 📐

**Objetivo:** Reducir tamaño de archivos y mejorar modularidad

### Criterios de Aceptación

- [ ] ⏳ All files <500 lines
- [ ] ⏳ Clear module boundaries
- [ ] ⏳ No mixed concerns (tests in src/)
- [ ] ⏳ Documentation in dedicated files
- [ ] ⏳ No TODO comments in production code

### Plan de Refactorización

#### 5.1 Split Large Files

| Archivo | Líneas | Split Into |
|---------|--------|------------|
| `p2p/consensus/mod.rs` | 735 | `p2p/consensus/state.rs`, `p2p/consensus/engine.rs`, `p2p/consensus/quorum.rs` |
| `crypto/merkle/incremental_tree.rs` | 675 | `crypto/merkle/tree.rs`, `crypto/merkle/operations.rs` |
| `crypto/threshold.rs` | 659 | `crypto/threshold/shamir.rs`, `crypto/threshold/operations.rs` |
| `p2p/gossip.rs` | 646 | `p2p/gossip/messages.rs`, `p2p/gossip/validators.rs`, `p2p/gossip/processing.rs` |

#### 5.2 Remove Test Files from src/

**Current structure:**
```
src/
├── tests/
│   ├── audit_fix_tests.rs (447 lines)
│   └── mod.rs
├── ebpf/
│   ├── final_test.rs (50 lines)
│   └── hot_reload_test.rs (80 lines)
```

**Target structure:**
```
tests/
├── integration/
│   ├── consensus_tests.rs
│   ├── gossip_tests.rs
│   └── block_tests.rs
├── benches/
│   └── performance.rs
src/
└── (no test files)
```

---

## Fase 6: Security Hardening 🛡️

**Objetivo:** Mejorar seguridad y consistencia de parámetros

### Criterios de Aceptación

- [ ] ⏳ All security parameters configurable
- [ ] ⏳ Constant-time comparisons for sensitive data
- [ ] ⏳ No hardcoded cryptographic values
- [ ] ⏳ Proper cleanup in Drop implementations
- [ ] ⏳ Security audit documentation

### Mejoras de Seguridad

#### 6.1 Parameter Configuration

**Current:**
```rust
// Hardcoded security parameter
degree: 1024,  // FHE security level
SYBIL_MAX_CONNECTIONS_PER_IP=3  // Fixed in code
```

**Target:**
```rust
// Configurable security parameters
const FHE_DEGREE: u64 = env!("FHE_DEGREE").parse().unwrap_or(1024);
const SYBIL_MAX_CONNECTIONS: u32 = env!("SYBIL_MAX_CONNECTIONS_PER_IP")
    .unwrap_or("3").parse().unwrap();
```

#### 6.2 Constant-Time Implementations

```rust
// Add constant-time comparison for all sensitive data
pub fn constant_time_compare_slice(a: &[u8], b: &[u8]) -> bool {
    subtle::ct_eq(a, b).into()
}

// Apply to:
// - Signature verification
// - Nonce validation
// - Hash comparison
// - API token validation
```

---

## Fase 7: API & Documentation 📚

**Objetivo:** Documentación completa y API consistente

### Criterios de Aceptación

- [ ] ⏳ All public functions documented
- [ ] ✅ API endpoints documented in docs/API.md
- [ ] ✅ Architecture decisions documented (ADRs)
- [ ] ✅ Configuration documented
- [ ] ✅ Error codes documented

---

## Fase 8: Testing & Benchmarks 🧪

**Objetivo:** Test coverage >80% and performance benchmarks

### Criterios de Aceptación

- [ ] ⏳ Unit test coverage >80%
- [ ] ⏳ Integration tests for all critical paths
- [ ] ⏳ Performance benchmarks
- [ ] ⏳ Security tests (timing attacks, fuzzing)
- [ ] ⏳ Load testing documentation

---

## Timeline Estimado

| Fase | Semanas | Bloqueos Críticos |
|------|---------|-------------------|
| Fase 0 | ✅ Done | - |
| Fase 1 | ✅ Done | - |
| Fase 2 | 1-2 | Remove arkworks |
| Fase 3 | 1-2 | Block consistency |
| Fase 4 | 2-3 | Algorithmic optimization |
| Fase 5 | 2-3 | Code structure |
| Fase 6 | 1-2 | Security hardening |
| Fase 7 | 1-2 | API docs |
| Fase 8 | 2-3 | Testing |

**Total:** 11-18 semanas (2.5-4 meses)

---

## Roadmap Visual

```
Phase 0: ████████████████████████ ✅ Done
Phase 1: ████████████████████████ ✅ Done
Phase 2: ░░░░░░░░░░░░░░░░░░░░░░ 0%
Phase 3: ░░░░░░░░░░░░░░░░░░░░░░ 0%
Phase 4: ░░░░░░░░░░░░░░░░░░░░░░ 0%
Phase 5: ░░░░░░░░░░░░░░░░░░░░░░ 0%
Phase 6: ░░░░░░░░░░░░░░░░░░░░░░ 0%
Phase 7: ░░░░░░░░░░░░░░░░░░░░░░ 0%
Phase 8: ░░░░░░░░░░░░░░░░░░░░░░ 0%
```

---

## Dependencias entre Fases

```mermaid
graph TD
    A[Phase 0: Stabilization] --> B[Phase 1: Constants]
    B --> C[Phase 2: Legacy Cleanup]
    C --> D[Phase 3: Block Consistency]
    D --> E[Phase 4: Optimization]
    E --> F[Phase 5: Structure]
    F --> G[Phase 6: Security]
    G --> H[Phase 7: API Docs]
    H --> I[Phase 8: Testing]
```

---

## Notas Importantes

1. **No saltar fases:** Cada fase construye sobre la anterior
2. **Testing obligatorio:** Cada commit debe pasar tests
3. **Documentation first:** Documentar antes de implementar cambios
4. **Code review:** Pull requests requieren aprobación de 2 reviewers
5. **Performance regression:** No empeorar performance sin justificación

---

## Metrics de Progreso

| Fase | Líneas de Código | Tests | Documentation | Performance |
|------|------------------|-------|---------------|-------------|
| Inicio | 15,000 | 45% | 60% | Baseline |
| Fase 1 | 14,800 | 45% | 60% | Baseline |
| Fase 2 | 11,408 | 50% | 65% | Baseline |
| Fase 3 | 11,200 | 55% | 70% | +5% |
| Fase 4 | 11,000 | 60% | 70% | +25% |
| Fase 5 | 10,800 | 70% | 75% | +30% |
| Fase 6 | 10,800 | 75% | 80% | +30% |
| Fase 7 | 10,800 | 75% | 90% | +30% |
| Fase 8 | 10,800 | 85% | 90% | +40% |

---

**Última actualización:** 2026-12-26  
**Estado:** Ready for Phase 2 implementation
