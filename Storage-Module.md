# Storage Module

Base de datos RocksDB embebida: modelado de datos, persistencia, backup y recovery automático.

---

## Arquitectura de Storage

```
┌─────────────────────────────────────────────────────────────────┐
│                    STORAGE LAYER (RocksDB)                        │
│                                                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │              Application API                              │   │
│  │  (api/, consensus/, security/, p2p/)                      │   │
│  └──────────────────────┬───────────────────────────────────┘   │
│                         │                                        │
│  ┌──────────────────────▼───────────────────────────────────┐   │
│  │              db/rocksdb.rs                                │   │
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
│  │              db/backup.rs                                 │   │
│  │  ┌────────────────────────────────────────────────────┐  │   │
│  │  │  Backup Manager                                    │  │   │
│  │  │  · Scheduled backups cada 6h                       │  │   │
│  │  │  · Latest backup symlink                           │  │   │
│  │  │  · Auto-recovery from latest                       │  │   │
│  │  └────────────────────────────────────────────────────┘  │   │
│  └──────────────────────────────────────────────────────────┘   │
│                                                                   │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                  Filesystem Layout                        │   │
│  │                                                          │   │
│  │  /var/lib/ebpf-blockchain/{hostname}/                    │   │
│  │  ├── BLOCKING_STORE  (blocks, txs, state, consensus)     │   │
│  │  ├── PEERSTORE_DB    (peers, addresses, sybil)           │   │
│  │  ├── PROCESSED_DB    (nonces, replay protection)         │   │
│  │  └── identity.key      (Ed25519 keypair)                 │   │
│  │                                                          │   │
│  │  /var/lib/ebpf-blockchain/backups/{hostname}/            │   │
│  │  ├── 2026-01-15T10:00:00Z/                               │   │
│  │  ├── 2026-01-15T16:00:00Z/                               │   │
│  │  └── latest → 2026-01-15T16:00:00Z/                      │   │
│  └──────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────┘
```

---

## Modelado de Datos

### Key-Value Schema Completo

#### 1. Bloques

```
Key:   block:{height}
Value: Block (bincode serialized)

Key:   latest_height
Value: u64  — último bloque conocido
```

#### 2. Transacciones

```
Key:   tx:{id}
Value: Transaction (bincode serialized)
```

#### 3. Estado del Nodo

```
Key:   state:height
Value: u64

Key:   state:proposer_index
Value: u64

Key:   state:validators
Value: Vec<String> (bincode) — peer IDs de validators

Key:   state:slashed_validators
Value: Vec<String> (bincode)
```

#### 4. Votos y Consenso

```
Key:   votes:{tx_id}:{validator_id}
Value: SignedVote (bincode) — votos individuales

Key:   votes:{tx_id}:count
Value: u64 — cantidad de votos para tx

Key:   consensus_timeout:{tx_id}
Value: u64 — timestamp del timeout (30s)
```

#### 5. Peers (Peer Store)

```
Key:   peer_addr:{peer_id}
Value: Multiaddr (bincode)

Key:   peer_info:{peer_id}
Value: PeerInfo (bincode)

Key:   peer_reputation:{peer_id}
Value: i32

Key:   ip_conn:{ip}:{peer_id}
Value: [u8; 1]

Key:   whitelist_peer:{peer_id}
Value: [u8; 1] = 1

Key:   verifying_key:{peer_id}
Value: [u8; 32] — Ed25519 public key
```

#### 6. Replay Protection

```
Key:   processed_tx:{sender_key}
Value: u64  — last nonce

Key:   processed:{tx_id}
Value: u64  — timestamp (para limpieza)
```

#### 7. Slashing Events

```
Key:   slashing:{validator_id}
Value: Vec<SlashingEvent> (bincode)
```

#### 8. Checkpoints

```
Key:   checkpoint:{height}
Value: Checkpoint (bincode)
```

#### 9. Identidad del Nodo

```
Key:   (file system)
Path: /var/lib/ebpf-blockchain/{hostname}/identity.key
Value: Ed25519 keypair (64 bytes: 32 private + 32 public)
```

---

## Configuración de RocksDB

```rust
// Ubicación: ebpf-node/src/db/rocksdb.rs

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
| `create_if_missing` | true | Crear DB si no existe |
| `max_open_files` | 1000 | Límite de archivos abiertos |
| `compression_type` | SNAPPY | Compresión rápida |
| `max_write_buffer_number` | 4 | Máximo memtables en memoria |
| `min_write_buffer_number_to_merge` | 2 | Mínimo buffers para merge |
| `level_zero_file_num_compaction_trigger` | 4 | L0 files para iniciar compaction |
| `target_file_size_base` | 64MB | Tamaño objetivo por level |

---

## Backup y Recovery

### Backup Schedule

```
Cada 6 horas (00:00, 06:00, 12:00, 18:00):
┌──────────────────────────────────────────────────────┐
│ 1. Crear timestamp: 2026-01-15T10:00:00Z             │
│ 2. Backup dir: /var/lib/ebpf-blockchain/backups/     │
│    {hostname}/{timestamp}/                            │
│ 3. RocksDB backup_to_dir()                            │
│ 4. Actualizar symlink "latest"                        │
│ 5. Cleanup: mantener últimos 7 backups                │
│ 6. backup_created_total.inc()                         │
└──────────────────────────────────────────────────────┘
```

### Recovery Process

```
Nodo inicia → init_db()
        │
        ├─ data_path existe → abrir RocksDB normalmente
        │
        └─ NO existe → buscar backup más reciente
                    │
                    ▼
            /var/lib/ebpf-blockchain/backups/{host}/latest
                    │
                    ▼
            Restaurar desde "latest"
                    │
                    ▼
            Abrir RocksDB con datos restaurados
                    │
                    ▼
            Verificar latest_height vs último checkpoint
```

---

## Operaciones de Base de Datos

### CRUD de Bloques

```rust
// Insertar bloque
fn store_block(&self, block: &Block) -> anyhow::Result<()> {
    let block_data = bincode::serialize(block)?;
    self.db.put(format!("block:{}", block.height), block_data)?;
    self.db.put(b"latest_height", bincode::serialize(&block.height)?)?;
    Ok(())
}

// Obtener bloque por height
fn get_block(&self, height: u64) -> anyhow::Result<Option<Block>> {
    let key = format!("block:{}", height);
    match self.db.get(key.as_bytes())? {
        Some(bytes) => Ok(Some(bincode::deserialize(&bytes)?)),
        None => Ok(None),
    }
}
```

---

## Métricas de Base de Datos

| Métrica | Tipo | Descripción |
|---|---|---|
| `ebpf_node_rocksdb_write_rate_bytes_total` | IntCounter | Bytes escritos en RocksDB |
| `ebpf_node_rocksdb_db_size_bytes` | IntGauge | Tamaño actual de la DB |
| `backup_created_total` | IntCounter | Backups creados |

---

## Referencias

- [ADR-004: RocksDB Storage](../adr/004-rocksdb-storage.md)
- [rocksdb.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/db/rocksdb.rs)
- [backup.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/db/backup.rs)
- [RocksDB Documentation](https://rocksdb.org/docs/)
