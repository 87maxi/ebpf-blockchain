# Storage Module

Base de datos RocksDB embebida: modelado de datos, persistencia, backup y recovery automático.

---

## Arquitectura de Storage

```
┌─────────────────────────────────────────────────────────────────┐
│                    STORAGE LAYER (RocksDB)                       │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                  Application API                         │   │
│  │  (api/, consensus/, security/, p2p/)                     │   │
│  └──────────────────────┬───────────────────────────────────┘   │
│                         │                                        │
│  ┌──────────────────────▼───────────────────────────────────┐   │
│  │              db/rocksdb.rs                               │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  RocksDB Instance                                  │  │   │
│  │  │  · LSM-tree engine                                 │  │   │
│  │  │  · Compresión SNAPPY                               │  │   │
│  │  │  · Max open files: 1000                            │  │   │
│  │  │  · Create if missing                               │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  └──────────────────────┬───────────────────────────────────┘   │
│                         │                                        │
│  ┌──────────────────────▼───────────────────────────────────┐   │
│  │              db/backup.rs                                │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  Backup Manager                                    │  │   │
│  │  │  · Scheduled backups cada 6h                       │  │   │
│  │  │  · Latest backup symlink                           │  │   │
│  │  │  · Auto-recovery from latest                       │  │   │
│  │  │  · Manual backup via API                           │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                  Filesystem Layout                       │   │
│  │                                                          │   │
│  │  /var/lib/ebpf-blockchain/                               │   │
│  │  ├── data/                                               │   │
│  │  │   ├── node-1/                                        │   │
│  │  │   │   ├── BLOCKING_STORE (blocks, txs, state)        │   │
│  │  │   │   ├── PEERSTORE_DB (peers, addresses)            │   │
│  │  │   │   ├── PROCESSED_DB (nonces, replay protection)   │   │
│  │  │   │   └── validator_key (Ed25519 keypair)            │   │
│  │  │   ├── node-2/                                        │   │
│  │  │   └── node-3/                                        │   │
│  │  │                                                      │   │
│  │  └── backups/                                           │   │
│  │      ├── node-1/                                        │   │
│  │      │   ├── 2026-01-15T10:00:00Z/                      │   │
│  │      │   ├── 2026-01-15T16:00:00Z/                      │   │
│  │      │   └── latest → 2026-01-15T16:00:00Z/             │   │
│  │      ├── node-2/                                        │   │
│  │      └── node-3/                                        │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

---

## Modelado de Datos

### Key-Value Schemas

#### 1. Bloques

```
Key:   block:{height}
Value: Block (bincode serialized)

Key:   block_hash:{hash}
Value: height (u64)  — reverse index

Key:   chain_head
Value: height (u64)  — último bloque conocido
```

#### 2. Transacciones

```
Key:   tx:{id}
Value: Transaction (bincode serialized)

Key:   tx_block:{tx_id}
Value: height (u64)  — en qué bloque fue incluido

Key:   tx_pending:{nonce}:{sender_key}
Value: Transaction (bincode serialized)  — mempool
```

#### 3. Estado del Nodo

```
Key:   state:height
Value: u64  — altura actual del chain

Key:   state:proposer_index
Value: u64  — índice del proponente actual

Key:   state:validators
Value: Vec<PublicKey> (bincode)  — set de validadores

Key:   state:slashed_validators
Value: Vec<PublicKey> (bincode)  — validadores slashing

Key:   state:next_nonce:{sender_key}
Value: u64  — próximo nonce esperado por sender
```

#### 4. Votos y Consenso

```
Key:   vote:{height}:{validator_id}
Value: SignedVote (bincode)

Key:   block_votes:{height}
Value: Vec<SignedVote> (bincode)  — todos los votos del bloque
```

#### 5. Peers (Peer Store)

```
Key:   peer_addr:{peer_id}
Value: Multiaddr (bincode)

Key:   peer_info:{peer_id}
Value: PeerInfo (bincode)

Key:   peer_reputation:{peer_id}
Value: i32  — score de reputación

Key:   ip_conn:{ip}:{peer_id}
Value: u32  — contador Sybil

Key:   whitelist_peer:{peer_id}
Value: u32  = 1
```

#### 6. Replay Protection

```
Key:   processed_tx:{sender_key}
Value: ProcessedTx {
    last_nonce: u64,
    timestamp: u64
}
```

#### 7. Slashing Events

```
Key:   slashing:{height}:{validator_id}
Value: SlashingEvent (bincode)

Key:   slashing_index:{reason}:{height}
Value: validator_id  — índice para consulta
```

#### 8. Checkpoints

```
Key:   checkpoint:{height}
Value: Checkpoint (bincode)

Key:   checkpoint_index:{height}
Value: 1  — para iteración
```

---

## Configuración de RocksDB

```rust
// Ubicado en: ebpf-node/src/db/rocksdb.rs

let opts = Options::default()
    .create_if_missing(true)
    .create_missing_column_families(true)
    .max_open_files(1000)
    .set_compression_type(CompressionType::Snappy)
    .set_max_write_buffer_number(4)
    .set_min_write_buffer_number_to_merge(2)
    .set_level_zero_file_num_compaction_trigger(4)
    .set_target_file_size_base(64 * 1024 * 1024);  // 64MB

let db = DB::open(&opts, data_path).expect("Failed to open RocksDB");
```

### Parámetros Clave

| Parámetro | Valor | Propósito |
|---|---|---|
| `max_open_files` | 1000 | Límite de archivos abiertos simultáneos |
| `compression_type` | SNAPPY | Compresión rápida (balance velocidad/tamaño) |
| `max_write_buffer_number` | 4 | Máximo de memtables en memoria |
| `min_write_buffer_number_to_merge` | 2 | Mínimo de buffers para merge |
| `level_zero_file_num_compaction_trigger` | 4 | Nivel L0 para iniciar compaction |
| `target_file_size_base` | 64MB | Tamaño objetivo de files por level |

---

## Backup y Recovery

### Backup Schedule

```
┌────────────────────────────────────────────────────────────┐
│                  Backup Scheduler                          │
│                                                            │
│  Cada 6 horas:                                             │
│  ┌──────────────────────────────────────────────────────┐ │
│  │ 00:00 → Backup completo                              │ │
│  │ 06:00 → Backup completo                              │ │
│  │ 12:00 → Backup completo                              │ │
│  │ 18:00 → Backup completo                              │ │
│  └──────────────────────────────────────────────────────┘ │
│                                                            │
│  Retención: Últimos 7 backups                              │
│  Cleanup automático de backups antiguos                    │
└────────────────────────────────────────────────────────────┘
```

### Backup Process

```rust
fn create_backup(&self) -> Result<String> {
    // 1. Crear timestamp del backup
    let timestamp = Utc::now().format("%Y-%m-%dT%H:%M:%SZ");
    let backup_dir = format!(
        "/var/lib/ebpf-blockchain/backups/{}/{}",
        hostname, timestamp
    );
    
    // 2. Crear snapshot de RocksDB
    let snapshot = self.db.snapshot();
    
    // 3. Exportar datos al directorio de backup
    self.db.backup_to_dir(&backup_dir, true)?;
    
    // 4. Actualizar symlink "latest"
    std::os::unix::fs::symlink(&backup_dir, latest_path)?;
    
    // 5. Cleanup de backups antiguos (> 7)
    self.cleanup_old_backups()?;
    
    // 6. Métrica
    backup_created_total.inc();
    
    Ok(timestamp)
}
```

### Recovery Process

```
Nodo inicia
        │
        ▼
1. Verificar si data_path existe
        │
        ├─ SÍ → Abrir RocksDB normalmente
        │
        └─ NO → Buscar backup más reciente
                    │
                    ▼
            2. /var/lib/ebpf-blockchain/backups/{host}/latest
                    │
                    ▼
            3. Restaurar desde "latest"
                    │
                    ▼
            4. Abrir RocksDB con datos restaurados
                    │
                    ▼
            5. Verificar chain_head vs último checkpoint
                    │
                    ├─ Chain_head >= checkpoint → OK
                    │
                    └─ Chain_head < checkpoint → Replay desde checkpoint
```

---

## Operaciones de Base de Datos

### CRUD de Bloques

```rust
// Insertar bloque
fn store_block(&self, block: &Block) -> Result<()> {
    // 1. Serializar y almacenar
    let value = bincode::serialize(block)?;
    self.db.put(format!("block:{}", block.height), value)?;
    
    // 2. Índice inverso por hash
    let value = bincode::serialize(&block.height)?;
    self.db.put(format!("block_hash:{}", hex::encode(block.hash)), value)?;
    
    // 3. Actualizar chain head
    let value = bincode::serialize(&block.height)?;
    self.db.put("chain_head", value)?;
    
    Ok(())
}

// Obtener bloque por height
fn get_block(&self, height: u64) -> Result<Option<Block>> {
    let key = format!("block:{}", height);
    match self.db.get(key)? {
        Some(bytes) => Ok(Some(bincode::deserialize(&bytes)?)),
        None => Ok(None),
    }
}

// Obtener bloque por hash
fn get_block_by_hash(&self, hash: &[u8; 32]) -> Result<Option<Block>> {
    let height_bytes = self.db.get(format!("block_hash:{}", hex::encode(hash)))?;
    match height_bytes {
        Some(bytes) => {
            let height: u64 = bincode::deserialize(&bytes)?;
            self.get_block(height)
        }
        None => Ok(None),
    }
}
```

### Mempool Operations

```rust
// Agregar transacción pendiente
fn add_pending_tx(&self, tx: &Transaction) -> Result<()> {
    let key = format!("tx_pending:{}:{}", tx.nonce, hex::encode(tx.sender));
    let value = bincode::serialize(tx)?;
    self.db.put(key, value)?;
    Ok(())
}

// Remover transacción confirmada
fn remove_confirmed_tx(&self, tx_id: &str) -> Result<()> {
    self.db.delete(format!("tx:{}", tx_id))?;
    // Buscar y remover de mempool
    // ...
    Ok(())
}

// Obtener top N transacciones pendientes
fn get_pending_txs(&self, limit: usize) -> Result<Vec<Transaction>> {
    // Iterar tx_pending:{*} y devolver limit
    Ok(txs)
}
```

---

## Métricas de Base de Datos

| Métrica | Tipo | Descripción |
|---|---|---|
| `db_operations_total` | Counter | Operaciones totales de DB (put/get/delete) |
| `db_write_rate` | Gauge | Rate de escrituras por segundo |
| `db_size_bytes` | Gauge | Tamaño actual de la base de datos |
| `db_compaction_count` | Counter | Compacciones realizadas |
| `backup_created_total` | Counter | Backups creados |
| `backup_recovery_count` | Counter | Recoveries ejecutados |

---

## Referencias

- [ADR-004: RocksDB Storage](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/004-rocksdb-storage.md)
- [rocksdb.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/db/rocksdb.rs)
- [backup.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/db/backup.rs)
- [RocksDB Documentation](https://rocksdb.org/docs/)
- [bincode Documentation](https://github.com/bincode-org/bincode)
