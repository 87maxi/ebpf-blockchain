# GUÍA DE REARQUITECTURA - eBPF Blockchain

**Objetivo:** Transformar el sistema actual a una arquitectura hexagonal con módulos de alto aislamiento  
**Fecha:** 16 de diciembre de 2026  
**Estado:** Propuesta de Diseño

---

## VISIÓN GENERAL

### Principios de Diseño Propuestos

1. **Alto Aislamiento** - Cada módulo puede ser testado y reemplazado independientemente
2. **Baja Acoplamiento** - Dependencias apuntan hacia adentro (Dependency Inversion)
3. **Single Responsibility** - Cada módulo tiene UNA sola razón para cambiar
4. **Testability** - Dominio testable sin infraestructura
5. **Observability** - Metrics, logs, traces en cada capa

---

## ARQUITECTURA HEXAGONAL PROPUESTA

```
┌─────────────────────────────────────────────────────────────────────┐
│                        DOMAIN LAYER                                  │
│  (Reglas de negocio, entidades, repositorios abstractos)            │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │                    core/                                       │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌────────────────────┐    │  │
│  │  │   block.rs  │  │ transaction │  │    consensus.rs    │    │  │
│  │  │             │  │     .rs     │  │                    │    │  │
│  │  └─────────────┘  └─────────────┘  └────────────────────┘    │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌────────────────────┐    │  │
│  │  │   vote.rs   │  │   slashing  │  │  validation.rs     │    │  │
│  │  │             │  │     .rs     │  │                    │    │  │
│  │  └─────────────┘  └─────────────┘  └────────────────────┘    │  │
│  └──────────────────────────────────────────────────────────────┘  │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │              core/port/                                        │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌────────────────────┐    │  │
│  │  │block_repo   │  │ tx_repo     │  │ consensus_port.rs  │    │  │
│  │  │.rs           │  │   .rs       │  │                    │    │  │
│  │  │trait Block   │  │trait Tx     │  │trait Consensus     │    │  │
│  │  └─────────────┘  └─────────────┘  └────────────────────┘    │  │
│  └──────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
                            ▲
                            │ Inversión de dependencias
┌─────────────────────────────────────────────────────────────────────┐
│                      APPLICATION LAYER                               │
│  (Orquestación, casos de uso, adaptadores de puertos)               │
│                                                                      │
│  ┌──────────────────────────────────────────────────────────────┐  │
│  │                 application/                                   │  │
│  │  ┌─────────────┐  ┌─────────────┐  ┌────────────────────┐    │  │
│  │  │block_service│  │tx_service   │  │ consensus_service  │    │  │
│  │  │.rs          │  │   .rs       │  │      .rs           │    │  │
│  │  │create_block │  │submit_tx    │  │ propose_block      │    │  │
│  │  │vote_on_tx   │  │validate_tx  │  │ check_quorum       │    │  │
│  │  └─────────────┘  └─────────────┘  └────────────────────┘    │  │
│  └──────────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────────┘
                            ▲
                            │ Puertos implementados
┌─────────────────────────────────────────────────────────────────────┐
│                       INFRASTRUCTURE LAYER                           │
│  (Implementaciones concretas de puertos, frameworks, frameworks)    │
│                                                                      │
│  ┌─────────────────────────┐  ┌─────────────────────────────────┐  │
│  │      adapters/          │  │            ports/               │  │
│  │  ┌─────────────┐        │  │  ┌─────────────┐  ┌───────────┐  │  │
│  │  │   api/      │        │  │  │block_repo  │  │tx_repo    │  │  │
│  │  │  ┌─────────┐│        │  │  │  (RocksDB) │  │ (RocksDB) │  │  │
│  │  │  │Axum     ││        │  │  └─────────────┘  └───────────┘  │  │
│  │  │  │Handler  ││        │  │  ┌─────────────┐  ┌───────────┐  │  │
│  │  │  └─────────┘│        │  │  │p2p_port    │  │ebpf_port   │  │  │
│  │  └─────────────┘        │  │  │ (libp2p)   │  │  (aya)     │  │  │
│  │  ┌─────────────┐        │  │  └─────────────┘  └───────────┘  │  │
│  │  │   p2p/      │        │  │  ┌─────────────┐  ┌───────────┐  │  │
│  │  │  ┌─────────┐│        │  │  │metrics_port│  │security   │  │  │
│  │  │  │libp2p   ││        │  │  │(Prometheus)│  │ (replay)  │  │  │
│  │  │  └─────────┘│        │  │  └─────────────┘  └───────────┘  │  │
│  │  └─────────────┘        │  └─────────────────────────────────┘  │
│  │  ┌─────────────┐                                        │      │
│  │  │   db/       │                                        │      │
│  │  │  ┌─────────┐│                                        │      │
│  │  │  │RocksDB  ││                                        │      │
│  │  │  └─────────┘│                                        │      │
│  │  └─────────────┘                                        │      │
│  └─────────────────────────┘                              │      │
│         ┌─────────────┐                                    │      │
│         │  ebpf/      │                                    │      │
│         │  ┌─────────┐│                                    │      │
│         │  │aya eBPF ││                                    │      │
│         │  └─────────┘│                                    │      │
│         └─────────────┘                                    │      │
└──────────────────────────────────────────────────────────────┘
```

---

## ESTRUCTURA DE CARPETAS PROPUESTA

```
ebpf-blockchain/
├── core/                          # DOMAIN LAYER
│   ├── blocks/
│   │   ├── block.rs              # Entidad Block
│   │   ├── block_hash.rs         # Tipo fuerte para hash
│   │   └── errors.rs             # Errores de dominio
│   ├── transactions/
│   │   ├── transaction.rs
│   │   ├── transaction_id.rs
│   │   └── errors.rs
│   ├── consensus/
│   │   ├── consensus_engine.rs   # Motor de consenso
│   │   ├── quorum.rs             # Lógica de quorum 2/3
│   │   ├── validator.rs          # Tipo Validator
│   │   ├── vote.rs
│   │   ├── signed_vote.rs
│   │   └── slashing.rs
│   ├── security/
│   │   ├── replay_protection.rs
│   │   ├── sybil_protection.rs
│   │   ├── eclipse_protection.rs
│   │   └── peer_auth.rs
│   ├── ports/                    # REPOSITORIOS ABSTRACTOS
│   │   ├── block_repository.rs
│   │   ├── transaction_repository.rs
│   │   ├── vote_repository.rs
│   │   ├── consensus_repository.rs
│   │   ├── security_repository.rs
│   │   └── network_port.rs
│   └── lib.rs
│
├── application/                   # APPLICATION LAYER
│   ├── services/
│   │   ├── block_service.rs
│   │   ├── transaction_service.rs
│   │   ├── consensus_service.rs
│   │   └── security_service.rs
│   ├── use_cases/
│   │   ├── propose_block.rs
│   │   ├── validate_transaction.rs
│   │   ├── process_vote.rs
│   │   └── check_quorum.rs
│   └── lib.rs
│
├── infrastructure/                # INFRASTRUCTURE LAYER
│   ├── adapters/
│   │   ├── api/                   # API REST (Axum)
│   │   │   ├── handlers/
│   │   │   │   ├── health_handler.rs
│   │   │   │   ├── node_handler.rs
│   │   │   │   ├── network_handler.rs
│   │   │   │   ├── transaction_handler.rs
│   │   │   │   ├── block_handler.rs
│   │   │   │   └── security_handler.rs
│   │   │   ├── middleware/
│   │   │   │   ├── auth.rs
│   │   │   │   ├── logging.rs
│   │   │   │   └── metrics.rs
│   │   │   └── router.rs
│   │   ├── p2p/                  # P2P (libp2p)
│   │   │   ├── swarm.rs
│   │   │   ├── gossip.rs
│   │   │   ├── dht.rs
│   │   │   └── event_loop.rs
│   │   ├── ebpf/                 # eBPF (aya)
│   │   │   ├── loader.rs
│   │   │   ├── xdp.rs
│   │   │   ├── kprobes.rs
│   │   │   └── hot_reload.rs
│   │   └── db/                   # Database
│   │       ├── rocksdb_repo.rs
│   │       └── backup.rs
│   ├── ports/                    # IMPLEMENTACIONES DE PUERTOS
│   │   ├── block_repository_impl.rs
│   │   ├── transaction_repository_impl.rs
│   │   ├── vote_repository_impl.rs
│   │   ├── consensus_repository_impl.rs
│   │   ├── network_port_impl.rs
│   │   └── security_port_impl.rs
│   ├── metrics/
│   │   ├── prometheus.rs
│   │   └── system_metrics.rs
│   └── lib.rs
│
├── shared/                        # CÓDIGO COMPARTIDO
│   ├── types/
│   │   ├── peer_id.rs
│   │   ├── timestamp.rs
│   │   ├── block_height.rs
│   │   └── signature.rs
│   ├── errors/
│   │   ├── app_error.rs
│   │   └── domain_error.rs
│   ├── config/
│   │   ├── cli.rs
│   │   └── node_config.rs
│   └── lib.rs
│
├── ebpf-node-ebpf/               # KERNEL SPACE (eBPF)
│   ├── src/
│   │   ├── main.rs
│   │   ├── lib.rs
│   │   └── programs/
│   │       ├── xdp.rs
│   │       ├── kprobes.rs
│   │       ├── ringbuf.rs
│   │       └── maps.rs
│   └── Cargo.toml
│
├── tests/                         # TESTS INTEGRACIÓN
│   ├── consensus_test.rs
│   ├── security_test.rs
│   ├── p2p_test.rs
│   └── ebpf_test.rs
│
├── main.rs                       # ENTRY POINT
├── Cargo.toml
└── rustfmt.toml
```

---

## IMPLEMENTACIÓN DETALLADA POR MÓDULO

### 1. CORE/DOMAIN LAYER

#### blocks/block.rs
```rust
use crate::types::{BlockHash, BlockHeight, PeerId, Timestamp};
use crate::errors::BlockError;

#[derive(Clone, Debug)]
pub struct Block {
    pub height: BlockHeight,
    pub hash: BlockHash,
    pub parent_hash: BlockHash,
    pub proposer: PeerId,
    pub timestamp: Timestamp,
    pub transactions: Vec<TransactionId>,
    pub quorum_votes: u64,
    pub total_validators: u64,
}

impl Block {
    /// Crea un nuevo bloque con hash SHA-256
    pub fn new(
        height: BlockHeight,
        parent_hash: BlockHash,
        proposer: PeerId,
        transactions: Vec<TransactionId>,
        timestamp: Timestamp,
    ) -> Result<Self, BlockError> {
        let hash = Self::compute_sha256_hash(&height, &parent_hash, &proposer, &timestamp, &transactions)?;
        
        Ok(Self {
            height,
            hash,
            parent_hash,
            proposer,
            timestamp,
            transactions,
            quorum_votes: 0,
            total_validators: 0,
        })
    }
    
    /// Hash SHA-256 criptográfico
    fn compute_sha256_hash(
        height: &BlockHeight,
        parent_hash: &BlockHash,
        proposer: &PeerId,
        timestamp: &Timestamp,
        transactions: &[TransactionId],
    ) -> Result<BlockHash, BlockError> {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        hasher.update(height.to_bytes());
        hasher.update(parent_hash.as_bytes());
        hasher.update(proposer.as_bytes());
        hasher.update(timestamp.to_bytes());
        for tx in transactions {
            hasher.update(tx.as_bytes());
        }
        
        Ok(BlockHash::from(hasher.finalize().as_slice()))
    }
}
```

#### core/ports/block_repository.rs
```rust
use crate::blocks::Block;
use crate::errors::DomainError;

/// Puerto abstracto para acceso a bloques
pub trait BlockRepository: Send + Sync {
    /// Guardar bloque
    fn save(&self, block: &Block) -> Result<(), DomainError>;
    
    /// Obtener bloque por altura
    fn get_by_height(&self, height: u64) -> Result<Option<Block>, DomainError>;
    
    /// Obtener última altura
    fn latest_height(&self) -> Result<Option<u64>, DomainError>;
    
    /// Obtener bloque por hash
    fn get_by_hash(&self, hash: &str) -> Result<Option<Block>, DomainError>;
}
```

### 2. APPLICATION LAYER

#### application/services/consensus_service.rs
```rust
use std::sync::Arc;
use crate::core::ports::{
    BlockRepository,
    TransactionRepository,
    VoteRepository,
    ConsensusPort,
};
use crate::application::use_cases::{propose_block, check_quorum, process_vote};

pub struct ConsensusService {
    block_repo: Arc<dyn BlockRepository>,
    tx_repo: Arc<dyn TransactionRepository>,
    vote_repo: Arc<dyn VoteRepository>,
    consensus_port: Arc<dyn ConsensusPort>,
}

impl ConsensusService {
    pub fn new(
        block_repo: Arc<dyn BlockRepository>,
        tx_repo: Arc<dyn TransactionRepository>,
        vote_repo: Arc<dyn VoteRepository>,
        consensus_port: Arc<dyn ConsensusPort>,
    ) -> Self {
        Self {
            block_repo,
            tx_repo,
            vote_repo,
            consensus_port,
        }
    }
    
    /// Procesar voto entrante
    pub async fn process_incoming_vote(
        &self,
        vote: Vote,
        validator_id: PeerId,
    ) -> Result<(), ApplicationError> {
        // Validar voto
        process_vote::validate(&vote, &validator_id)?;
        
        // Guardar voto
        self.vote_repo.save(&vote)?;
        
        // Verificar si se alcanzó quorum
        let quorum_reached = check_quorum::check(
            &vote.tx_id,
            &self.vote_repo,
            &self.consensus_port,
        )?;
        
        if quorum_reached {
            // Crear bloque
            let transactions = self.tx_repo.get_pending()?;
            propose_block::propose(
                &self.block_repo,
                &self.vote_repo,
                &transactions,
            )?;
        }
        
        Ok(())
    }
}
```

### 3. INFRASTRUCTURE LAYER

#### infrastructure/adapters/api/handlers/transaction_handler.rs
```rust
use axum::{
    Json,
    extract::State,
    http::StatusCode,
};
use crate::application::services::transaction_service::TransactionService;
use crate::shared::types::TransactionCreateRequest;
use crate::shared::errors::AppError;

pub struct TransactionHandler {
    service: TransactionService,
}

impl TransactionHandler {
    pub fn new(service: TransactionService) -> Self {
        Self { service }
    }
    
    pub async fn create_transaction(
        State(handler): State<TransactionHandler>,
        Json(request): Json<TransactionCreateRequest>,
    ) -> Result<Json<TransactionResponse>, (StatusCode, Json<AppError>)> {
        match handler.service.submit_transaction(request).await {
            Ok(response) => Ok(Json(response)),
            Err(AppError::Validation(e)) => {
                Err((StatusCode::BAD_REQUEST, Json(e.into())))
            }
            Err(AppError::Internal(e)) => {
                Err((StatusCode::INTERNAL_SERVER_ERROR, Json(e.into())))
            }
        }
    }
}
```

#### infrastructure/ports/block_repository_impl.rs
```rust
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
        let key = format!("block:{}", block.height);
        let value = bincode::serialize(block)?;
        self.db.put(key.as_bytes(), value)?;
        
        // Actualizar latest_height
        let latest_key = b"latest_height";
        let latest_val = bincode::serialize(&block.height)?;
        self.db.put(latest_key, latest_val)?;
        
        Ok(())
    }
    
    fn get_by_height(&self, height: u64) -> Result<Option<Block>, DomainError> {
        let key = format!("block:{}", height);
        let value = self.db.get(key.as_bytes())?;
        
        match value {
            Some(bytes) => {
                let block: Block = bincode::deserialize(&bytes)?;
                Ok(Some(block))
            }
            None => Ok(None),
        }
    }
    
    fn latest_height(&self) -> Result<Option<u64>, DomainError> {
        let value = self.db.get(b"latest_height")?;
        
        match value {
            Some(bytes) => {
                let height: u64 = bincode::deserialize(&bytes)?;
                Ok(Some(height))
            }
            None => Ok(None),
        }
    }
}
```

---

## BENEFICIOS DE LA NUEVA ARQUITECTURA

### 1. **Testability Mejorada**

```rust
// Unit test del domain sin infraestructura
#[cfg(test)]
mod tests {
    use crate::core::blocks::Block;
    use crate::core::consensus::quorum::check_quorum;
    
    #[test]
    fn test_block_hash_is_deterministic() {
        let block = Block::new(...).unwrap();
        let hash1 = block.hash;
        let hash2 = block.compute_hash();
        assert_eq!(hash1, hash2);
    }
    
    #[test]
    fn test_quorum_requires_2_thirds() {
        let validators = vec!["v1", "v2", "v3", "v4", "v5"];
        let votes = vec!["v1", "v2", "v3"]; // 3/5 = 60%
        assert!(!check_quorum(&validators, &votes));
        
        let votes = vec!["v1", "v2", "v3", "v4"]; // 4/5 = 80%
        assert!(check_quorum(&validators, &votes));
    }
}
```

### 2. **Swapabilidad de Implementaciones**

```rust
// Puede cambiar de RocksDB a SQLite sin tocar el domain
pub struct SQLiteBlockRepository { /* ... */ }
impl BlockRepository for SQLiteBlockRepository { /* ... */ }

// Puede cambiar de Axum a Hyper
pub struct HyperHandler { /* ... */ }
```

### 3. **Alto Aislamiento de Responsabilidades**

| Capa | Responsabilidad | Puede ser testada sin |
|------|-----------------|----------------------|
| Domain | Reglas de negocio | Infraestructura |
| Application | Orquestación | Frameworks específicos |
| Infrastructure | Implementaciones concretas | Reglas de negocio |

### 4. **Observabilidad Integrada**

```rust
// Cada módulo expone sus propias métricas
pub struct ConsensusMetrics {
    pub rounds_total: Counter,
    pub blocks_proposed: Counter,
    pub quorum_reached: Counter,
}

impl ConsensusService {
    pub fn propose_block(&self) {
        self.metrics.rounds_total.inc();
        // ... lógica de propuesta
    }
}
```

---

## PLAN DE MIGRACIÓN

### Fase 1: Definir Domain Layer (2 semanas)

1. [ ] Extraer entidades a `core/`
   - [ ] `Block`
   - [ ] `Transaction`
   - [ ] `Vote`
   - [ ] `SignedVote`
2. [ ] Definir tipos fuertes
   - [ ] `BlockHash`
   - [ ] `TransactionId`
   - [ ] `ValidatorId`
3. [ ] Crear repositorios abstractos
   - [ ] `BlockRepository` trait
   - [ ] `TransactionRepository` trait
   - [ ] `VoteRepository` trait

### Fase 2: Aplicación Layer (2 semanas)

1. [ ] Implementar services
   - [ ] `BlockService`
   - [ ] `TransactionService`
   - [ ] `ConsensusService`
2. [ ] Definir use cases
   - [ ] `ProposeBlock`
   - [ ] `ValidateTransaction`
   - [ ] `ProcessVote`
3. [ ] Implementar lógica de negocio

### Fase 3: Infrastructure Layer (3 semanas)

1. [ ] Implementar adapters de API
   - [ ] Axum handlers
   - [ ] Middleware (logging, metrics)
2. [ ] Implementar adapters P2P
   - [ ] libp2p port implementation
   - [ ] Event loop refactoring
3. [ ] Implementar adapters eBPF
   - [ ] aya port implementation
   - [ ] Hot reload refactor
4. [ ] Implementar repositories con RocksDB

### Fase 4: Cleanup y Refactorización (1 semana)

1. [ ] Eliminar código duplicado
2. [ ] Actualizar tests
3. [ ] Documentar APIs
4. [ ] Verificar compilación y tests

---

## MIGRACIÓN DE CÓDIGO ACTUAL

### mapeo de Archivos Actuales → Nueva Estructura

| Archivo Actual | Nueva Ubicación | Acción |
|----------------|-----------------|--------|
| `main.rs` (455 líneas) | `main.rs` (nuevo, <50 líneas) | **REFACTOR** |
| `config/node.rs` (648 líneas) | `core/` + `shared/types/` | **DIVIDIR** |
| `p2p/event_loop.rs` (856 líneas) | `infrastructure/adapters/p2p/` | **MOVER + DIVIDIR** |
| `ebpf/loader.rs` | `infrastructure/adapters/ebpf/` | **MOVER** |
| `api/router.rs` | `infrastructure/adapters/api/router.rs` | **MOVER** |
| `security/replay.rs` | `core/security/` + `infrastructure/ports/` | **DIVIDIR** |
| `metrics/prometheus.rs` | `infrastructure/metrics/prometheus.rs` | **MOVER** |
| `db/rocksdb.rs` | `infrastructure/ports/*_impl.rs` | **MOVER + REDISEÑAR** |

---

## VERIFICACIÓN DE LA ARQUITECTURA

### Checklist de Calidad

- [ ] **Dependency Rule**: Las flechas de importación apuntan al centro (Domain)
- [ ] **No Framework Lock-in**: El domain no depende de Axum, libp2p, aya
- [ ] **Interface Segregation**: Cada port tiene el mínimo de métodos necesario
- [ ] **Test Coverage**: Cada componente tiene tests unitarios
- [ ] **Documentation**: Cada módulo tiene doc-comments
- [ ] **Error Handling**: Errores tipados y específicos por capa

### Métricas de Calidad Objetivo

| Métrica | Actual | Objetivo |
|---------|--------|----------|
| Líneas en main.rs | 455 | <50 |
| Líneas en event_loop.rs | 856 | <200 (dividido) |
| Módulos sin tests | Varios | 0 |
| unwrap() en path crítico | 20+ | 0 |
| Dead code warnings | Varios | 0 |

---

## CONCLUSIONES

La arquitectura hexagonal propuesta proporciona:

1. **Aislamiento máximo** entre capas
2. **Testabilidad** del dominio sin infraestructura
3. **Flexibilidad** para cambiar frameworks
4. **Claridad** en responsabilidades
5. **Mantenibilidad** a largo plazo

**Tiempo estimado de migración:** 8 semanas  
**Riesgo:** Medio (requiere refactorización significativa)  
**Recomendación:** Implementar en fases, verificando cada paso con tests

---

**Fin de la Guía de Reactitectura**  
**Próximo paso:** Implementar Fase 1 (Domain Layer)
