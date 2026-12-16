# GUÍA DE SIMPLIFICACIÓN DE ESTRUCTURAS DE DATOS

**Fecha:** 16 de diciembre de 2026  
**Objetivo:** Simplificar estructuras de datos para mejorar legibilidad y mantenibilidad

---

## 1. ANÁLISIS DE COMPLEJIDAD ACTUAL

### 1.1. Estructuras Demasiado Complejas

#### A. Block Structure con Hash Inconsistente

**Código actual:**
```rust
#[derive(Clone, Serialize, Deserialize, Debug)]
pub struct Block {
    pub height: u64,
    pub hash: String,           // ← Problema: String en lugar de tipo fuerte
    pub parent_hash: String,    // ← Problema: String en lugar de tipo fuerte
    pub proposer: String,       // ← Problema: String en lugar de PeerId
    pub timestamp: u64,
    pub transactions: Vec<String>,  // ← Problema: Vec<String> en lugar de Vec<TransactionId>
    pub quorum_votes: u64,
    total_validators: u64,
}
```

**Problemas:**
- Uso de `String` para identificadores (no hay validación de tipo)
- Implementación de hash con `DefaultHasher` (inseguro)
- Vec<String> para transacciones (no tipado)

**Solución propuesta:**
```rust
// core/types/block_hash.rs
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BlockHash([u8; 32]);  // SHA-256 produce 32 bytes

impl BlockHash {
    pub fn new(hash: &[u8]) -> Self {
        let mut bytes = [0u8; 32];
        bytes.copy_from_slice(&hash[..32]);
        Self(bytes)
    }
    
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
    
    pub fn to_hex(&self) -> String {
        hex::encode(&self.0)
    }
}

// core/types/block_height.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockHeight(u64);

impl BlockHeight {
    pub fn new(height: u64) -> Self {
        Self(height)
    }
    
    pub fn value(&self) -> u64 {
        self.0
    }
}

// core/types/transaction_id.rs
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TransactionId(String);  // Puede ser hash o ID generado

impl TransactionId {
    pub fn new(id: String) -> Self {
        Self(id)
    }
    
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

// core/types/peer_id.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PeerId(libp2p::identity::PeerId);

impl PeerId {
    pub fn new(peer_id: libp2p::identity::PeerId) -> Self {
        Self(peer_id)
    }
    
    pub fn as_libp2p(&self) -> &libp2p::identity::PeerId {
        &self.0
    }
}

// core/blocks/block.rs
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
    pub fn new(
        height: BlockHeight,
        parent_hash: BlockHash,
        proposer: PeerId,
        transactions: Vec<TransactionId>,
        timestamp: Timestamp,
    ) -> Result<Self, BlockError> {
        let hash = Self::compute_sha256_hash(
            &height.value(),
            &parent_hash,
            &proposer.as_libp2p().to_base58(),
            &timestamp.value(),
            &transactions,
        )?;
        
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
    
    fn compute_sha256_hash(
        height: u64,
        parent_hash: &BlockHash,
        proposer: &str,
        timestamp: u64,
        transactions: &[TransactionId],
    ) -> Result<BlockHash, BlockError> {
        use sha2::{Sha256, Digest};
        
        let mut hasher = Sha256::new();
        hasher.update(height.to_be_bytes());
        hasher.update(parent_hash.as_bytes());
        hasher.update(proposer.as_bytes());
        hasher.update(timestamp.to_be_bytes());
        for tx in transactions {
            hasher.update(tx.as_str().as_bytes());
        }
        
        Ok(BlockHash::new(&hasher.finalize()))
    }
}
```

---

### 1.2. NodeState con Exceso de Campos

**Código actual:**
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
    pub blocks_proposed: u64,        // ← Inmemoria, se pierde al reinicio
    pub transactions_processed: u64, // ← Inmemoria, se pierde al reinicio
    pub hot_reload_manager: Arc<...>, // ← dead_code
    pub proposer_rotation_index: Arc<Mutex<u64>>,
    pub validator_peers: Arc<Mutex<Vec<String>>>,
    pub signing_key: Arc<Mutex<Option<ed25519_dalek::SigningKey>>>,
    pub verifying_key: Arc<ed25519_dalek::VerifyingKey>,
}
```

**Problemas:**
- Contadores en memoria (se pierden al reinicio)
- `hot_reload_manager` marcado como `dead_code`
- Vec<String> en lugar de tipos fuertes
- Arc<Mutex<T>> para datos que no se comparten realmente

**Solución propuesta:**
```rust
// application/state/node_state.rs
use std::sync::Arc;

pub struct NodeState {
    // Configuración estática
    pub config: Arc<NodeConfig>,
    
    // Identidad del nodo
    pub identity: NodeIdentity,
    
    // Dependencias inyectadas (puertos abstractos)
    pub db: Arc<dyn BlockRepository + TransactionRepository + VoteRepository>,
    
    // Componentes de seguridad
    pub security: Arc<SecurityModule>,
    
    // Canales para comunicación
    pub tx_rpc: mpsc::Sender<Transaction>,
    pub tx_ws: broadcast::Sender<NodeEvent>,
    
    // Métricas persistentes (en DB, no en memoria)
    pub stats: Arc<NodeStats>,
}

#[derive(Clone)]
pub struct NodeIdentity {
    pub peer_id: PeerId,
    pub public_key: Vec<u8>,
    pub signing_key: Arc<Mutex<ed25519_dalek::SigningKey>>,
    pub verifying_key: ed25519_dalek::VerifyingKey,
}

#[derive(Clone)]
pub struct NodeStats {
    pub blocks_proposed: Arc<AtomicU64>,
    pub transactions_processed: Arc<AtomicU64>,
    pub start_time: Arc<AtomicU64>,  // Unix timestamp, no Instant
}

impl NodeState {
    pub fn new(
        config: Arc<NodeConfig>,
        db: Arc<dyn BlockRepository + TransactionRepository + VoteRepository>,
        security: Arc<SecurityModule>,
        identity: NodeIdentity,
        tx_rpc: mpsc::Sender<Transaction>,
        tx_ws: broadcast::Sender<NodeEvent>,
    ) -> Self {
        Self {
            config,
            identity,
            db,
            security,
            tx_rpc,
            tx_ws,
            stats: Arc::new(NodeStats {
                blocks_proposed: Arc::new(AtomicU64::new(0)),
                transactions_processed: Arc::new(AtomicU64::new(0)),
                start_time: Arc::new(AtomicU64::new(
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .unwrap()
                        .as_secs(),
                )),
            }),
        }
    }
    
    pub fn inc_blocks_proposed(&self) {
        self.stats.blocks_proposed.fetch_add(1, std::sync::Ordering::Relaxed);
    }
    
    pub fn inc_transactions_processed(&self) {
        self.stats.transactions_processed.fetch_add(1, std::sync::Ordering::Relaxed);
    }
}
```

---

### 1.3. Vote y SignedVote con Serialización Compleja

**Código actual:**
```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vote {
    pub tx_id: String,
    pub voter_id: String,
    pub timestamp: u64,
    pub validator_id: String,
}

#[derive(Clone, Debug)]
pub struct SignedVote {
    pub vote: Vote,
    pub signature: Signature,
}

// Implementación manual de Serialize/Deserialize porque Signature no la implementa
impl Serialize for SignedVote {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::ser::SerializeStruct,
    {
        let mut state = serializer.serialize_struct("SignedVote", 2)?;
        state.serialize_field("vote", &self.vote)?;
        let sig_bytes: Vec<u8> = self.signature.to_bytes().to_vec();
        state.serialize_field("signature", &sig_bytes)?;
        state.end()
    }
}
// ... y un Visitor complejo para Deserialize
```

**Problema:**
- `ed25519_dalek::Signature` no implementa `Serialize/Deserialize`
- Implementación manual compleja y propensa a errores

**Solución propuesta:**
```rust
// core/types/signature.rs
use ed25519_dalek::{Signature, SIGNATURE_LENGTH};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ed25519Signature {
    inner: [u8; SIGNATURE_LENGTH],
}

impl Ed25519Signature {
    pub fn new(signature: Signature) -> Self {
        Self {
            inner: signature.to_bytes(),
        }
    }
    
    pub fn inner(&self) -> &Signature {
        unsafe { &*(self.inner.as_ptr() as *const Signature) }
    }
    
    pub fn verify(&self, message: &[u8], vk: &ed25519_dalek::VerifyingKey) -> Result<(), ed25519_dalek::VerificationError> {
        vk.verify_strict(message, self.inner())
    }
}

// Implementación manual de Serialize/Deserialize
impl Serialize for Ed25519Signature {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        use serde::ser::SerializeSeq;
        let mut seq = serializer.serialize_seq(Some(SIGNATURE_LENGTH))?;
        for byte in &self.inner {
            seq.serialize_element(byte)?;
        }
        seq.end()
    }
}

impl<'de> Deserialize<'de> for Ed25519Signature {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        use serde::de::{self, SeqAccess};
        
        struct SignatureVisitor;
        
        impl<'de> de::Visitor<'de> for SignatureVisitor {
            type Value = Ed25519Signature;
            
            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a sequence of 64 bytes")
            }
            
            fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
            where
                A: SeqAccess<'de>,
            {
                let mut bytes = [0u8; SIGNATURE_LENGTH];
                for i in 0..SIGNATURE_LENGTH {
                    bytes[i] = seq.next_element()?
                        .ok_or_else(|| de::Error::invalid_length(i, &self))?;
                }
                Ok(Ed25519Signature { inner: bytes })
            }
        }
        
        deserializer.deserialize_seq(SignatureVisitor)
    }
}

// Vote simplificado
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vote {
    pub tx_id: TransactionId,
    pub voter_id: PeerId,
    pub validator_id: PeerId,
    pub timestamp: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SignedVote {
    pub vote: Vote,
    pub signature: Ed25519Signature,
}
```

---

## 2. ESTRUCTURAS A SIMPLIFICAR

### 2.1. Eliminar Tipos Redundantes

**Actual (redundante):**
```rust
pub struct Vote {
    pub tx_id: String,
    pub voter_id: String,
    pub validator_id: String,
    pub timestamp: u64,
}
```

**Simplificado:**
```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Vote {
    pub tx_id: TransactionId,
    pub voter_id: PeerId,
    pub validator_id: PeerId,
    pub timestamp: u64,
}
```

### 2.2. Eliminar Vec<String> para IDs

**Actual (redundante):**
```rust
pub struct Block {
    pub transactions: Vec<String>,
}
```

**Simplificado:**
```rust
pub struct Block {
    pub transactions: Vec<TransactionId>,
}
```

### 2.3. Unificar Timestamp

**Actual (inconsistente):**
```rust
// Varios lugares usan u64 para timestamps
pub timestamp: u64,
pub start_time: std::time::Instant,
```

**Simplificado:**
```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timestamp(u64);  // Unix timestamp en segundos

impl Timestamp {
    pub fn now() -> Self {
        Self(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        )
    }
    
    pub fn value(&self) -> u64 {
        self.0
    }
}

// Usar Timestamp en todas las estructuras
pub struct Block {
    pub timestamp: Timestamp,
    // ...
}

pub struct Vote {
    pub timestamp: Timestamp,
    // ...
}
```

---

## 3. MAPAS DE ESTADO SIMPLIFICADOS

### 3.1. Claves de Base de Datos

**Actual (inconsistente):**
```rust
let key = format!("{}:{}", NONCE_KEY_PREFIX, sender);
let key = format!("{}{}", PROCESSED_TX_PREFIX, tx_id);
let key = format!("block:{}", height);
```

**Simplificado:**
```rust
// shared/db/key_prefix.rs
pub struct DbKey(&'static str);

impl DbKey {
    pub const NONCE: DbKey = DbKey("nonce");
    pub const PROCESSED_TX: DbKey = DbKey("tx");
    pub const BLOCK: DbKey = DbKey("block");
    pub const SLASHING: DbKey = DbKey("slashing");
    pub const CHECKPOINT: DbKey = DbKey("checkpoint");
    pub const VALIDATOR: DbKey = DbKey("validator");
    pub const WHITELIST: DbKey = DbKey("whitelist");
}

impl DbKey {
    pub fn composite(&self, parts: &[&str]) -> String {
        let key = format!("{}:{}", self.0, parts.join(":"));
        key
    }
}

// Uso simplificado
let key = DbKey::NONCE.composite(&[sender]);
let key = DbKey::BLOCK.composite(&[height.to_string().as_str()]);
```

### 3.2. Reducir Overhead de String

**Actual:**
```rust
pub fn update_nonce(&self, sender: &str, nonce: u64) -> anyhow::Result<()> {
    let key = format!("{}:{}", NONCE_KEY_PREFIX, sender);
    self.db.put(key.as_bytes(), nonce.to_string().as_bytes())?;
    Ok(())
}
```

**Simplificado:**
```rust
pub fn update_nonce(&self, sender: &PeerId, nonce: u64) -> anyhow::Result<()> {
    let key = DbKey::NONCE.composite(&[sender.to_string().as_str()]);
    // Usar bincode para serialización eficiente
    self.db.put(key.as_bytes(), bincode::serialize(&nonce)?)?;
    Ok(())
}
```

---

## 4. MÉTRICAS SIMPLIFICADAS

### 4.1. Unificar tipos de métricas

**Actual (mix de Gauge y Counter):**
```rust
// Inconsistente: usando Gauge para contadores
pub static ref XDP_PACKETS_PROCESSED: IntGauge = register_int_gauge!(
    "ebpf_node_xdp_packets_processed_total",
    "Total number of packets processed"
);

// Correcto: Counter para totales
pub static ref BLOCKS_PROPOSED: IntCounter = register_int_counter!(
    "ebpf_node_blocks_proposed_total",
    "Total number of blocks proposed"
);
```

**Simplificado:**
```rust
lazy_static! {
    // --- Contadores (monótonamente crecientes) ---
    pub static ref XDP_PACKETS_PROCESSED: IntCounter = register_int_counter!(
        "ebpf_node_xdp_packets_processed_total",
        "Total number of packets processed"
    ).unwrap();
    
    pub static ref BLOCKS_PROPOSED: IntCounter = register_int_counter!(
        "ebpf_node_blocks_proposed_total",
        "Total number of blocks proposed"
    ).unwrap();
    
    // --- Gages (valores que suben y bajan) ---
    pub static ref XDP_BLACKLIST_SIZE: IntGauge = register_int_gauge!(
        "ebpf_node_xdp_blacklist_size",
        "Current size of the XDP blacklist"
    ).unwrap();
    
    pub static ref PEERS_CONNECTED: IntGauge = register_int_gauge!(
        "ebpf_node_peers_connected",
        "Current number of connected peers"
    ).unwrap();
    
    // --- Histograms (distribuciones) ---
    pub static ref NETWORK_LATENCY: Histogram = register_histogram!(
        "ebpf_node_network_latency_seconds",
        "Network latency distribution"
    ).unwrap();
}
```

---

## 5. SECUENCIA DE REFACTORIZACIÓN

### Fase 1: Tipos Fuertes (1 semana)

```bash
# Crear directorio de tipos fuertes
mkdir -p core/types

# Mover/crear tipos
mv core/types/block_hash.rs
mv core/types/block_height.rs
mv core/types/transaction_id.rs
mv core/types/peer_id.rs
mv core/types/signature.rs
mv core/types/timestamp.rs

# Actualizar Block, Vote, Transaction
# Usar tipos fuertes en lugar de String
```

### Fase 2: Simplificar NodeState (1 semana)

```bash
# Crear nueva estructura de NodeState
# Eliminar dead_code (hot_reload_manager)
# Migrar contadores a AtomicU64
# Actualizar serialización de SignedVote
```

### Fase 3: Simplificar Claves DB (1 semana)

```bash
# Crear sistema de claves unificado
# Actualizar todos los repositorios
# Reemplazar format! con DbKey::composite
```

### Fase 4: Unificar Métricas (3 días)

```bash
# Revisar todas las métricas
# Corregir tipos (Counter vs Gauge)
# Actualizar documentación
```

---

## 6. BENEFICIOS DE LA SIMPLIFICACIÓN

| Aspecto | Antes | Después |
|---------|-------|---------|
| **Tipado** | String para todo | Tipos fuertes (BlockHash, PeerId, etc.) |
| **Seguridad** | DefaultHasher | SHA-256 criptográfico |
| **Legibilidad** | Vec<String> | Vec<TransactionId> |
| **Estructura** | NodeState con 18 campos | NodeState con 6 campos |
| **Métricas** | Mix de tipos | Unificado (Counter/Gauge/Histogram) |
| **Claves DB** | format! manual | DbKey::composite |
| **Dead Code** | hot_reload_manager | Eliminado |
| **Tests** | Integrados | Unitarios separados |

---

## 7. MÉTRICAS DE CALIDAD

### Antes de Refactorización

| Métrica | Valor |
|---------|-------|
| Líneas en node.rs | 648 |
| unwrap() count | 45+ |
| String IDs | 100% |
| Dead code warnings | 15+ |
| Métricas tipo incorrecto | 8 |
| Vec<String> para IDs | 20+ |

### Después de Refactorización (Objetivo)

| Métrica | Valor Objetivo |
|---------|----------------|
| Líneas en node.rs | <400 |
| unwrap() count | 0 (en path crítico) |
| String IDs | 0% |
| Dead code warnings | 0 |
| Métricas tipo correcto | 100% |
| Vec<String> para IDs | 0 |

---

## 8. CONCLUSIONES

La simplificación de estructuras de datos proporcionará:

1. **Seguridad Mejorada** - Tipos fuertes previenen errores de tipo
2. **Legibilidad Mejorada** - Vec<TransactionId> es más claro que Vec<String>
3. **Mantenibilidad Mejorada** - Tipos fuertes facilitan refactoring
4. **Performance Mejorada** - bincode es más eficiente que serialización JSON
5. **Testability Mejorada** - Tipos fuertes facilitan tests unitarios

**Tiempo estimado:** 3.5 semanas  
**Impacto:** Alto (cambio fundamental en el diseño)  
**Riesgo:** Medio (requiere tests exhaustivos)

---

**Próximo paso:** Implementar Fase 1 (Tipos Fuertes)
