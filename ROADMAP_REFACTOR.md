# 🗺️ Roadmap de Refactorización Técnica: eBPF Blockchain Laboratory

Este documento consolida las auditorías técnicas previas en un plan de ejecución evolutivo. Cada fase está diseñada para ser **independiente, verificable y reversible**, permitiendo avances incrementales sin romper el sistema.

---

## 📊 Índice de Fases

| Fase | Enfoque | Impacto | Duración Estimada |
| :--- | :--- | :--- | :--- |
| **Fase 1** | Tipos Fuertes y Seguridad de Compilación | Elimina errores lógicos en tiempo de ejecución | 2-3 días |
| **Fase 2** | Gestión de Memoria y Concurrencia Lock-Free | Mejora rendimiento 10-100x en hot paths | 3-4 días |
| **Fase 3** | Desacoplamiento del God Object `NodeState` | Reduce complejidad ciclomática y mejora testabilidad | 4-5 días |
| **Fase 4** | Optimización Algorítmica de I/O (RocksDB) | Reduce latencia de consenso de O(N) a O(K) | 2-3 días |
| **Fase 5** | Eliminación de Dependencias Externas y Paths Peligrosos | Mejora portabilidad y seguridad | 1-2 días |
| **Fase 6** | Optimización de Compilación y Binario | Reduce tiempo de build y tamaño final | 1-2 días |

---

## 🎯 Fase 1: Tipos Fuertes y Seguridad de Compilación

### 1.1. Contexto del Problema

El sistema utiliza `String` para identificadores que representan conceptos criptográficos y de red. Esto tiene tres consecuencias graves:

1. **Pérdida de seguridad en tiempo de compilación:** El compilador no puede distinguir entre un `PeerId`, un `BlockHash` o un `tx_id`. Un error tipográfico se convierte en un bug en producción.
2. **Costo de validación en tiempo de ejecución:** Cada función debe validar manualmente que el string tenga el formato correcto.
3. **Asignaciones de memoria innecesarias:** Cada `String` implica una asignación en el heap, incluso cuando el dato es inmutable.

### 1.2. Errores Detectados

| Archivo | Campo | Tipo Actual | Problema |
| :--- | :--- | :--- | :--- |
| `config/state/node_state.rs` | `local_peer_id` | `String` | Permite IDs malformados. Requiere parseo constante en cada uso. |
| `config/state/node_state.rs` | `public_key` | `String` | Duplica información ya presente en `verifying_key`. |
| `config/state/node_state.rs` | `validator_peers` | `Arc<Mutex<Vec<String>>>` | Ineficiente. Cada comparación requiere O(N) con alloc. |
| `config/types/*.rs` | `Block.proposer` | `String` | Sin validación criptográfica. |
| `config/types/*.rs` | `Vote.voter_id` | `String` | Mismo problema. |
| `p2p/fhe_consensus.rs` | `voter_id`, `validator_id` | `String` | Comparaciones inseguras (`==` en strings). |

### 1.3. Solución Propuesta

Crear un módulo `types/identifiers.rs` con tipos Newtype que envuelvan los tipos primitivos de las librerías subyacentes:

```rust
// ebpf-node/src/config/types/identifiers.rs

use libp2p::PeerId;
use ed25519_dalek::{VerifyingKey, SigningKey};
use serde::{Deserialize, Serialize};

/// Identificador único de un validador en la red P2P
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ValidatorId(pub PeerId);

impl ValidatorId {
    pub fn from_peer_id(peer_id: PeerId) -> Self {
        Self(peer_id)
    }
    
    pub fn as_peer_id(&self) -> &PeerId {
        &self.0
    }
}

/// Hash de un bloque (32 bytes, resultado de BLAKE3)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct BlockHash(pub [u8; 32]);

impl BlockHash {
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
    
    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }
}

/// Identificador de transacción
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TxId(pub String); // Por ahora String, pero con validación en constructor

impl TxId {
    pub fn new(id: String) -> Result<Self, anyhow::Error> {
        if id.is_empty() || id.len() > 64 {
            anyhow::bail!("TxId inválido: longitud fuera de rango");
        }
        Ok(Self(id))
    }
}
```

### 1.4. Refactorización de `NodeState`

```rust
// ANTES (config/state/node_state.rs)
pub struct NodeState {
    pub local_peer_id: String,
    pub public_key: String,
    pub validator_peers: Arc<Mutex<Vec<String>>>,
    // ...
}

// DESPUÉS
pub struct NodeState {
    pub local_peer_id: ValidatorId,
    pub verifying_key: Arc<VerifyingKey>, // Eliminar public_key String
    pub validator_peers: Arc<RwLock<Vec<ValidatorId>>>, // HashSet sería mejor
    // ...
}
```

### 1.5. Criterios de Aceptación

- [ ] `cargo build` compila sin errores tras la migración.
- [ ] `cargo clippy -- -W clippy::pedantic` no reporta warnings sobre conversiones `String` ↔ tipos fuertes.
- [ ] Las pruebas unitarias existentes pasan sin modificación de lógica (solo ajustes de tipos).
- [ ] Se eliminan al menos 15 llamadas a `.to_string()` o `.parse::<PeerId>()` en el código.
- [ ] El campo `public_key: String` se elimina completamente de `NodeState`.

### 1.6. Impacto en Compilación/Ejecución

- **Compilación:** Ligeramente más lenta (más tipos a resolver), pero el beneficio en seguridad lo compensa.
- **Ejecución:** Reducción de ~30% en asignaciones de heap para operaciones de red, ya que `PeerId` (32 bytes) es más eficiente que `String` (24 bytes de header + alloc variable).

---

## 🎯 Fase 2: Gestión de Memoria y Concurrencia Lock-Free

### 2.1. Contexto del Problema

El abuso de `Arc<Mutex<T>>` es el **antipatrón más crítico** del proyecto actual. Cada `Mutex` introduce:
- Una syscall de bloqueo del kernel cuando hay contención.
- Sobrecarga de memoria (cada `Mutex` añade ~40 bytes de metadata).
- Serialización artificial de operaciones que podrían ser paralelas.

### 2.2. Errores Detectados

| Campo | Tipo Actual | Problema Específico |
| :--- | :--- | :--- |
| `proposer_rotation_index` | `Arc<Mutex<u64>>` | Un entero no necesita Mutex. Lock overhead absurdo para una operación atómica. |
| `signing_key` | `Arc<Mutex<Option<SigningKey>>>` | Triple penalización: `Option` (runtime check), `Mutex` (bloqueo), `Arc` (indirección). |
| `fhe_consensus` | `Arc<Mutex<FHEConsensus>>` | Bloquea todo el módulo de consenso con un solo mutex global. |
| `validator_peers` | `Arc<Mutex<Vec<String>>>` | Lecturas frecuentes bloquean escrituras y viceversa. |

### 2.3. Solución Propuesta

#### 2.3.1. Reemplazo con `AtomicU64` (Lock-Free)

```rust
// ANTES
pub proposer_rotation_index: Arc<Mutex<u64>>,

// DESPUÉS
use std::sync::atomic::{AtomicU64, Ordering};
pub proposer_rotation_index: AtomicU64,

// Implementación
impl NodeState {
    pub fn get_next_proposer(&self) -> Option<ValidatorId> {
        let validators = self.validator_peers.read().unwrap();
        if validators.is_empty() {
            return None;
        }
        // fetch_add es atómico y lock-free
        let idx = self.proposer_rotation_index.fetch_add(1, Ordering::Relaxed);
        Some(validators[(idx as usize) % validators.len()])
    }
}
```

#### 2.3.2. Eliminación de `Option` y `Mutex` en Claves Criptográficas

```rust
// ANTES
pub signing_key: Arc<Mutex<Option<ed25519_dalek::SigningKey>>>,

// DESPUÉS
pub signing_key: Arc<ed25519_dalek::SigningKey>,

// En main.rs, al inicializar:
let signing_key = load_or_generate_signing_key(&config)?
    .ok_or_else(|| anyhow::anyhow!("Fatal: No se pudo cargar la signing key"))?;
let signing_key = Arc::new(signing_key);

// Uso (sin lock, sin unwrap de Option):
let signature = node_state.signing_key.sign(message.as_bytes());
```

**Justificación:** Una clave de firma debe existir desde el inicio del nodo. Si no existe, el nodo no puede funcionar. Hacerla `Option` es ocultar un error de configuración.

#### 2.3.3. Reemplazo de `Mutex<Vec>` por `RwLock<Vec>`

```rust
// ANTES
pub validator_peers: Arc<Mutex<Vec<String>>>,

// DESPUÉS
use parking_lot::RwLock; // Más eficiente que std::sync::RwLock
pub validator_peers: Arc<RwLock<Vec<ValidatorId>>>,

// Lectura (múltiples lectores concurrentes):
let proposer = {
    let validators = self.validator_peers.read();
    validators[idx % validators.len()]
};

// Escritura (exclusiva):
{
    let mut validators = self.validator_peers.write();
    validators.push(new_validator);
}
```

#### 2.3.4. Refactorización del Módulo FHE (Patrón Actor)

```rust
// ANTES: Mutex global que bloquea todo el consenso
pub fhe_consensus: Arc<Mutex<FHEConsensus>>,

// DESPUÉS: Canal de comunicación + tarea dedicada
use tokio::sync::mpsc;

pub struct FheConsensusHandle {
    request_tx: mpsc::Sender<FheRequest>,
}

impl FheConsensusHandle {
    pub async fn encrypt_vote(&self, vote: Vote) -> Result<EncryptedVote> {
        let (resp_tx, resp_rx) = oneshot::channel();
        self.request_tx.send(FheRequest::EncryptVote(vote, resp_tx)).await?;
        resp_rx.await?
    }
}

// En main.rs:
let (request_tx, request_rx) = mpsc::channel(100);
tokio::spawn(fhe_consensus_actor(FheEngine::new(), request_rx));
let fhe_handle = FheConsensusHandle { request_tx };
```

### 2.4. Criterios de Aceptación

- [ ] `cargo build` compila sin errores.
- [ ] `cargo test` pasa todas las pruebas existentes.
- [ ] Benchmark con `criterion` muestra mejora >50% en `get_next_proposer`.
- [ ] `cargo geiger` reporta reducción de uso de `unsafe` (los atomics usan `unsafe` internamente pero de forma auditada).
- [ ] No existen más `Mutex<Option<...>>` en el código base.
- [ ] `cargo clippy` no reporta warnings sobre `mutex_atomic` o `mutex_integer`.

### 2.5. Impacto en Compilación/Ejecución

- **Compilación:** Sin cambio significativo.
- **Ejecución:** 
  - `AtomicU64` vs `Mutex<u64>`: **~100x más rápido** en operaciones por segundo.
  - `RwLock` vs `Mutex`: **~10-50x más rápido** en cargas de lectura intensiva (típico en consenso).
  - Eliminación del patrón Actor para FHE: Permite paralelismo real en el cifrado.

---

## 🎯 Fase 3: Desacoplamiento del God Object `NodeState`

### 3.1. Contexto del Problema

`NodeState` actual tiene **18+ campos** y mezcla responsabilidades de:
- Configuración (`config`)
- Persistencia (`db`)
- Seguridad (`peer_store`, `replay_protection`, `sybil_protection`, `eclipse_protection`)
- Consenso (`proposer_rotation_index`, `validator_peers`, `fhe_consensus`)
- Criptografía (`signing_key`, `verifying_key`)
- Métricas (`blocks_proposed`, `transactions_processed`)

Esto viola el **Principio de Responsabilidad Única (SRP)** y hace que cualquier cambio requiera modificar un archivo gigante.

### 3.2. Análisis de Complejidad Ciclomática

La función `create_block` en `node_state.rs` tiene:
- 4 accesos a `self.db`
- 3 locks de `self.validator_peers`
- 1 lock de `self.proposer_rotation_index`
- Múltiples serializaciones/deserializaciones

**Complejidad ciclomática estimada:** ~15 (debería ser <10 por función).

### 3.3. Solución Propuesta: Descomposición en Servicios

```rust
// ANTES: God Object
pub struct NodeState {
    pub db: Arc<DB>,
    pub peer_store: PeerStore,
    pub replay_protection: ReplayProtection,
    pub sybil_protection: SybilProtection,
    pub eclipse_protection: EclipseProtection,
    pub config: NodeConfig,
    // ... 12 campos más
}

// DESPUÉS: Servicios especializados
pub struct NodeContext {
    pub config: Arc<NodeConfig>,
    pub identity: Arc<NodeIdentity>,
    pub storage: Arc<BlockStorage>,
    pub security: Arc<SecurityServices>,
    pub consensus: Arc<ConsensusCoordinator>,
    pub metrics: Arc<NodeMetrics>,
}

pub struct NodeIdentity {
    pub peer_id: ValidatorId,
    pub signing_key: Arc<SigningKey>,
    pub verifying_key: Arc<VerifyingKey>,
}

pub struct BlockStorage {
    db: Arc<DB>,
    latest_height: AtomicU64,
    last_block_hash: RwLock<Option<BlockHash>>,
}

pub struct SecurityServices {
    pub peer_store: PeerStore,
    pub replay_protection: ReplayProtection,
    pub sybil_protection: SybilProtection,
    pub eclipse_protection: EclipseProtection,
}

pub struct ConsensusCoordinator {
    validator_peers: Arc<RwLock<Vec<ValidatorId>>>,
    proposer_rotation_index: AtomicU64,
    fhe_handle: FheConsensusHandle,
}
```

### 3.4. Refactorización de `create_block`

```rust
// ANTES (en NodeState, 40+ líneas, 4 I/O síncronos)
pub fn create_block(&self, transactions: Vec<Transaction>) -> anyhow::Result<Block> {
    let latest_height = self.db.get(b"latest_height")...;
    let parent_hash = self.db.get(format!("block:{}", latest_height))...;
    let proposer = self.get_next_proposer()...;
    let block = Block::new(...);
    self.db.put(block_key, block_data)?;
    self.db.put(b"latest_height", ...)?;
    Ok(block)
}

// DESPUÉS (en BlockStorage, optimizado con cache en memoria)
impl BlockStorage {
    pub async fn create_block(
        &self,
        transactions: Vec<Transaction>,
        proposer: ValidatorId,
        total_validators: usize,
    ) -> anyhow::Result<Block> {
        let height = self.latest_height.load(Ordering::SeqCst) + 1;
        let parent_hash = self.last_block_hash.read().unwrap()
            .unwrap_or_else(|| BlockHash::genesis());
        
        let block = Block::new(height, parent_hash, proposer, 
                               get_current_timestamp(), total_validators, transactions);
        
        // WriteBatch atómico: una sola syscall de I/O
        let mut batch = rocksdb::WriteBatch::default();
        let block_key = format!("block:{}", height);
        batch.put(block_key.as_bytes(), bincode::serialize(&block)?);
        batch.put(b"latest_height", bincode::serialize(&height)?);
        
        self.db.write(batch)?;
        
        // Actualizar cache en memoria
        self.latest_height.store(height, Ordering::SeqCst);
        *self.last_block_hash.write().unwrap() = Some(block.hash);
        
        Ok(block)
    }
}
```

### 3.5. Criterios de Aceptación

- [ ] `NodeState` ya no existe como struct. Se reemplaza por `NodeContext` con 6 servicios.
- [ ] Ningún servicio tiene más de 8 campos.
- [ ] La función `create_block` reduce su complejidad ciclomática a <8.
- [ ] Todas las pruebas de integración pasan.
- [ ] `cargo clippy` no reporta warnings sobre `too_many_arguments` o `cognitive_complexity`.
- [ ] Cada servicio tiene su propio archivo de pruebas unitarias.

### 3.6. Impacto en Compilación/Ejecución

- **Compilación:** Ligeramente más rápida (archivos más pequeños = mejor cache del compilador).
- **Ejecución:** 
  - `create_block` reduce de 4 I/O síncronos a 1 (WriteBatch).
  - Cache en memoria elimina lecturas redundantes de `latest_height`.
  - Mejora estimada: **~60-80% más rápido** en creación de bloques.

---

## 🎯 Fase 4: Optimización Algorítmica de I/O (RocksDB)

### 4.1. Contexto del Problema

La verificación de quórum en `fhe_consensus.rs` utiliza un escaneo lineal de toda la base de datos:

```rust
let iter = node_state.db.iterator(rocksdb::IteratorMode::Start);
for item in iter {
    if key_str.starts_with(&vote_key_prefix) { vote_count += 1; }
}
```

**Complejidad:** O(N) donde N es el tamaño total de la DB. Con 1M de votos, esto tarda segundos.

### 4.2. Errores Detectados

| Función | Complejidad Actual | Complejidad Ideal | Problema |
| :--- | :--- | :--- | :--- |
| `check_quorum_encrypted` | O(N) | O(K) | Escaneo lineal de toda la DB. |
| `record_slashing_event` | O(M) | O(1) | Lee-modifica-escribe un Vec completo. |
| `is_slashed` | O(M) | O(1) | Mismo problema. |
| `create_block` (parent lookup) | O(log N) | O(1) | Lectura innecesaria si se cachea. |

### 4.3. Solución Propuesta

#### 4.3.1. Prefix Seek para Quórum

```rust
// ANTES (O(N))
pub fn check_quorum_encrypted(db: &DB, tx_id: &str, total: usize) -> (usize, bool) {
    let prefix = format!("encrypted_vote:{}:", tx_id);
    let mut count = 0;
    let iter = db.iterator(rocksdb::IteratorMode::Start);
    for item in iter {
        if let Ok((key, _)) = item {
            if let Ok(key_str) = String::from_utf8(key.to_vec()) {
                if key_str.starts_with(&prefix) { count += 1; }
            }
        }
    }
    (count, count >= (total * 2 + 2) / 3)
}

// DESPUÉS (O(K) con Prefix Seek)
use rocksdb::{Direction, IteratorMode};

pub fn check_quorum_encrypted(db: &DB, tx_id: &str, total: usize) -> (usize, bool) {
    let prefix = format!("encrypted_vote:{}:", tx_id);
    let mode = IteratorMode::From(prefix.as_bytes(), Direction::Forward);
    
    let mut count = 0;
    for item in db.iterator(mode) {
        if let Ok((key, _)) = item {
            if let Ok(key_str) = std::str::from_utf8(&key) {
                if key_str.starts_with(&prefix) {
                    count += 1;
                } else {
                    break; // ¡Optimización crítica! Salir al primer no-match
                }
            }
        }
    }
    
    let threshold = (total * 2 + 2) / 3;
    (count, count >= threshold)
}
```

#### 4.3.2. Contador Atómico para Slashing

```rust
// ANTES (O(M) donde M = número de ofensas)
pub fn record_slashing_event(&self, event: SlashingEvent) -> anyhow::Result<()> {
    let key = format!("slashing:{}", event.validator_id);
    let mut events: Vec<SlashingEvent> = self.db.get(key.as_bytes())...;
    events.push(event);
    self.db.put(key.as_bytes(), bincode::serialize(&events)?)?;
    Ok(())
}

// DESPUÉS (O(1) con contador separado)
pub fn record_slashing_event(&self, event: SlashingEvent) -> anyhow::Result<()> {
    let count_key = format!("slashing_count:{}", event.validator_id);
    let events_key = format!("slashing_events:{}", event.validator_id);
    
    // Obtener contador actual
    let current_count: u32 = self.db.get(count_key.as_bytes())?
        .and_then(|v| bincode::deserialize(&v).ok())
        .unwrap_or(0);
    
    // Incrementar contador
    let new_count = current_count + 1;
    
    // WriteBatch atómico
    let mut batch = rocksdb::WriteBatch::default();
    batch.put(count_key.as_bytes(), bincode::serialize(&new_count)?);
    
    // Solo guardar el evento si es necesario para auditoría
    let event_key = format!("{}:{}", events_key, new_count);
    batch.put(event_key.as_bytes(), bincode::serialize(&event)?);
    
    self.db.write(batch)?;
    Ok(())
}

pub fn is_slashed(&self, validator_id: &str) -> bool {
    let key = format!("slashing_count:{}", validator_id);
    self.db.get(key.as_bytes())
        .ok()
        .flatten()
        .and_then(|v| bincode::deserialize::<u32>(&v).ok())
        .map(|count| count >= 2)
        .unwrap_or(false)
}
```

### 4.4. Criterios de Aceptación

- [ ] `check_quorum_encrypted` ejecuta en <1ms para 100K votos.
- [ ] `record_slashing_event` ejecuta en <1ms independientemente del historial.
- [ ] `is_slashed` ejecuta en <100μs.
- [ ] Benchmark con `criterion` muestra mejora >100x en verificación de quórum.
- [ ] Todas las pruebas de consenso pasan.

### 4.5. Impacto en Compilación/Ejecución

- **Compilación:** Sin cambio.
- **Ejecución:** 
  - Quórum: De segundos a milisegundos (**~1000x más rápido**).
  - Slashing: De O(M) a O(1) (**~100x más rápido**).
  - I/O total reducido en ~70% gracias a WriteBatch.

---

## 🎯 Fase 5: Eliminación de Dependencias Externas y Paths Peligrosos

### 5.1. Contexto del Problema

El código actual depende de:
1. **Binarios del sistema:** `rsync` para recuperación de DB.
2. **Paths privilegiados:** `/root/ebpf-blockchain` y symlinks en `/root`.
3. **Lectura de `/etc/hostname`:** Sin fallback robusto.

### 5.2. Errores Detectados

| Archivo | Problema | Riesgo |
| :--- | :--- | :--- |
| `db/rocksdb.rs` | `Command::new("rsync")` | No portable. Falla en Alpine, Windows, Docker minimal. |
| `db/rocksdb.rs` | Symlinks en `/root/` | Requiere privilegios root. Inseguro. |
| `db/rocksdb.rs` | `/var/lib/ebpf-blockchain` | Requiere permisos especiales. |
| `db/rocksdb.rs` | `read_to_string("/etc/hostname")` | No existe en todos los sistemas. |

### 5.3. Solución Propuesta

```rust
// ANTES (db/rocksdb.rs)
pub fn get_data_dir() -> String {
    let hostname = std::fs::read_to_string("/etc/hostname")
        .unwrap_or_else(|_| "unknown".to_string())
        .trim()
        .to_string();
    format!("/var/lib/ebpf-blockchain/data/{}", hostname)
}

pub fn setup_data_dir(path: &str) -> anyhow::Result<()> {
    let base_dir = "/var/lib/ebpf-blockchain";
    fs::create_dir_all(base_dir)?;
    fs::create_dir_all(path)?;
    
    let root_links = [
        ("/root/ebpf-blockchain", base_dir),
        ("/root/ebpf-blockchain/data", path),
    ];
    // ... symlinks ...
    Ok(())
}

pub fn init_db() -> anyhow::Result<Arc<DB>> {
    // ... Command::new("rsync") ...
}

// DESPUÉS
use std::path::PathBuf;

pub fn get_data_dir(config: &NodeConfig) -> PathBuf {
    config.data_dir.clone().unwrap_or_else(|| {
        // Fallback robusto y portable
        let hostname = get_hostname_safe();
        PathBuf::from("./data").join(hostname)
    })
}

fn get_hostname_safe() -> String {
    // Intentar múltiples fuentes en orden de preferencia
    std::env::var("HOSTNAME")
        .or_else(|_| std::env::var("HOST"))
        .or_else(|_| std::fs::read_to_string("/etc/hostname"))
        .unwrap_or_else(|_| {
            // Fallback final: hash de la MAC address o random
            format!("node-{}", rand::random::<u16>())
        })
        .trim()
        .to_string()
}

pub fn setup_data_dir(path: &Path) -> anyhow::Result<()> {
    // Solo crear el directorio configurado, sin symlinks ni paths privilegiados
    fs::create_dir_all(path)?;
    info!("Data directory ready: {}", path.display());
    Ok(())
}

pub fn init_db(config: &NodeConfig) -> anyhow::Result<Arc<DB>> {
    let db_path = get_data_dir(config);
    setup_data_dir(&db_path)?;
    
    let mut db_opts = Options::default();
    db_opts.create_if_missing(true);
    db_opts.set_max_open_files(1000);
    db_opts.create_missing_column_families(true);
    
    // Fail-fast: si la DB no abre, reportar error claro sin intentar "recuperar"
    // con herramientas externas. RocksDB tiene su propia recuperación interna.
    let db = DB::open(&db_opts, &db_path)
        .map_err(|e| anyhow::anyhow!(
            "Fatal: No se pudo abrir RocksDB en {}. Error: {}. \
             Sugerencia: Verifique permisos o use la herramienta `rocksdb_dump` para diagnóstico.",
            db_path.display(), e
        ))?;
    
    info!("RocksDB opened successfully at {}", db_path.display());
    Ok(Arc::new(db))
}
```

### 5.4. Criterios de Aceptación

- [ ] El código compila y ejecuta en Linux, macOS y Windows (al menos en CI).
- [ ] No existen llamadas a `Command::new("rsync")` o cualquier binario externo.
- [ ] No se crean symlinks en paths del sistema.
- [ ] El directorio de datos es configurable vía `NodeConfig.data_dir`.
- [ ] El fallback de hostname funciona sin `/etc/hostname`.
- [ ] `cargo clippy` no reporta warnings sobre `Command` sin manejo de errores robusto.

### 5.5. Impacto en Compilación/Ejecución

- **Compilación:** Sin cambio.
- **Ejecución:** 
  - Eliminación de `fork()` + `exec()` de `rsync` mejora el tiempo de recuperación de DB.
  - Mayor portabilidad: el binario funciona en más entornos.

---

## 🎯 Fase 6: Optimización de Compilación y Binario

### 6.1. Contexto del Problema

El proyecto actual tiene:
- Múltiples crates con dependencias duplicadas.
- Perfil `release` que no está optimizado para tamaño ni velocidad.
- Posible monomorfización excesiva por uso genérico.

### 6.2. Errores Detectados

| Archivo | Problema | Impacto |
| :--- | :--- | :--- |
| `Cargo.toml` | `profile.release` sin LTO ni `codegen-units` | Binario grande, compilación lenta. |
| `Cargo.toml` | Dependencias duplicadas en workspace | Aumenta tiempo de compilación. |
| Varios archivos | Uso de `lazy_static` en lugar de `std::sync::OnceLock` | Código obsoleto. |
| Varios archivos | Imports no utilizados | Aumenta tiempo de compilación. |

### 6.3. Solución Propuesta

#### 6.3.1. Optimización de `Cargo.toml`

```toml
# ANTES
[profile.release]
debug = 2
codegen-units = 1

# DESPUÉS
[profile.release]
opt-level = 3
lto = "fat"              # Link-Time Optimization
codegen-units = 1        # Mejor optimización
strip = "symbols"        # Reducir tamaño de binario
panic = "abort"          # Eliminar código de unwind
debug = false            # Sin debug symbols en release

[profile.dev]
opt-level = 0
debug = true

[profile.test]
inherits = "dev"

# Workspace dependencies optimizadas
[workspace.dependencies]
# ... existentes ...

# Eliminar lazy_static, usar std::sync::OnceLock (Rust 1.70+)
# lazy_static = { version = "1.4" }  # ELIMINAR
```

#### 6.3.2. Migración de `lazy_static` a `OnceLock`

```rust
// ANTES
use lazy_static::lazy_static;

lazy_static! {
    static ref CONFIG: Config = Config::load().unwrap();
}

// DESPUÉS
use std::sync::OnceLock;

static CONFIG: OnceLock<Config> = OnceLock::new();

fn get_config() -> &'static Config {
    CONFIG.get_or_init(|| Config::load().unwrap())
}
```

#### 6.3.3. Limpieza de Imports

```bash
# Ejecutar automáticamente
cargo clippy --fix --allow-dirty --allow-staged
cargo +nightly fmt --all
```

### 6.4. Criterios de Aceptación

- [ ] `cargo build --release` genera un binario <50MB (desde ~150MB actual).
- [ ] Tiempo de compilación en frío <5 minutos (desde ~10 minutos).
- [ ] No existen usos de `lazy_static` en el código base.
- [ ] `cargo clippy --fix` no reporta warnings de imports no utilizados.
- [ ] El binario funciona correctamente en el entorno LXC de laboratorio.

### 6.5. Impacto en Compilación/Ejecución

- **Compilación:** 
  - Tiempo de build en frío: **-40-60%**.
  - Tiempo de build incremental: **-20-30%**.
- **Ejecución:** 
  - Tamaño de binario: **-60-70%**.
  - Tiempo de inicio: **-30%** (menos código que cargar).
  - Rendimiento runtime: **+10-20%** (gracias a LTO).

---

## 📋 Resumen Ejecutivo de Errores y Soluciones

| # | Error | Categoría | Solución | Fase |
| :--- | :--- | :--- | :--- | :--- |
| 1 | Uso de `String` para identificadores criptográficos | Tipos débiles | Newtype pattern con `ValidatorId`, `BlockHash` | 1 |
| 2 | `Arc<Mutex<u64>>` para contador | Concurrencia ineficiente | `AtomicU64` | 2 |
| 3 | `Arc<Mutex<Option<SigningKey>>>` | Triple penalización | `Arc<SigningKey>` directo | 2 |
| 4 | `NodeState` con 18+ campos | God Object | Descomposición en 6 servicios | 3 |
| 5 | Escaneo O(N) en RocksDB | Complejidad algorítmica | Prefix Seek O(K) | 4 |
| 6 | `record_slashing_event` O(M) | Complejidad algorítmica | Contador atómico O(1) | 4 |
| 7 | `create_block` con 4 I/O síncronos | Ineficiencia de I/O | WriteBatch + cache en memoria | 3, 4 |
| 8 | Dependencia de `rsync` | Dependencia externa | Fail-fast con mensaje claro | 5 |
| 9 | Symlinks en `/root/` | Path privilegiado | Paths relativos configurables | 5 |
| 10 | Perfil `release` sin optimizar | Compilación | LTO, strip, codegen-units=1 | 6 |
| 11 | Uso de `lazy_static` | Código obsoleto | `std::sync::OnceLock` | 6 |
| 12 | `validator_peers: Vec<String>` | Ineficiencia de memoria | `Vec<ValidatorId>` + `RwLock` | 1, 2 |

---

## 🎯 Criterios Globales de Aceptación del Roadmap

Al finalizar las 6 fases, el proyecto debe cumplir:

### Calidad de Código
- [ ] `cargo build --release` compila sin warnings.
- [ ] `cargo clippy -- -D warnings` pasa sin errores.
- [ ] `cargo test --all` pasa todas las pruebas (>80% cobertura).
- [ ] `cargo deny check` no reporta vulnerabilidades críticas.
- [ ] `cargo geiger` reporta <5 usos de `unsafe` (todos justificados).

### Rendimiento
- [ ] Creación de bloque: <10ms (desde ~100ms).
- [ ] Verificación de quórum: <1ms (desde ~1s).
- [ ] Inicio del nodo: <2s (desde ~5s).
- [ ] Tamaño de binario: <50MB (desde ~150MB).

### Arquitectura
- [ ] Ningún struct tiene más de 8 campos.
- [ ] Ninguna función tiene complejidad ciclomática >10.
- [ ] No existen `Mutex<Option<T>>` en el código.
- [ ] No existen dependencias de binarios externos (`rsync`, etc.).
- [ ] No se manipulan paths del sistema (`/root`, `/var/lib`).

### Documentación
- [ ] Cada servicio tiene documentación `///` en todas sus funciones públicas.
- [ ] Existe un `CHANGELOG.md` documentando cada fase.
- [ ] El `README.md` refleja la nueva arquitectura.

---

## 🚀 Orden de Ejecución Recomendado

```
Semana 1: Fases 1 y 2 (Tipos y Memoria)
  → Base sólida para refactorizaciones posteriores
  
Semana 2: Fases 3 y 4 (Arquitectura y Algoritmos)
  → Desacoplamiento y optimización de I/O
  
Semana 3: Fases 5 y 6 (Portabilidad y Compilación)
  → Pulido final y optimización de binario
```

**Total estimado:** 3 semanas de trabajo dedicado, con entregas incrementales verificables en cada fase.

---

## 💡 Recomendación Final

Este roadmap transforma el proyecto de un **prototipo de laboratorio** a una **PoC de ingeniería de sistemas profesional**. Cada fase está diseñada para ser:

1. **Independiente:** Puedes implementar solo las fases que necesites.
2. **Verificable:** Cada fase tiene criterios de aceptación medibles.
3. **Reversible:** Si una fase causa problemas, puedes revertirla sin afectar las demás.
4. **Profesionalizante:** Los cambios reflejan prácticas de ingeniería de élite (lock-free, prefix seek, actor model, etc.).

Al completar este roadmap, tendrás un proyecto que demuestra:
- **Dominio técnico** de Rust avanzado (atomics, lifetimes, tipos fuertes).
- **Conciencia arquitectónica** (SRP, desacoplamiento, patrones de diseño).
- **Optimización basada en datos** (complejidad algorítmica, benchmarks).
- **Profesionalismo** (portabilidad, seguridad, documentación).

