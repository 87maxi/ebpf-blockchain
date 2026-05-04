# Storage Module

Base de datos RocksDB embebida: modelado de datos, persistencia, backup y recovery automático.

---

## Arquitectura de Storage

```mermaid
graph TB
    subgraph Storage["STORAGE LAYER (RocksDB)"]
        direction TB

        subgraph AppAPI["Application API"]
            A1["api/"]
            A2["consensus/"]
            A3["security/"]
            A4["p2p/"]
        end

        subgraph RocksDB["db/rocksdb.rs"]
            R1["RocksDB Instance"]
            R2["LSM-tree engine"]
            R3["Compresión SNAPPY"]
            R4["Max open files: 1000"]
            R5["Create if missing"]
        end

        subgraph Backup["db/backup.rs"]
            B1["Backup Manager"]
            B2["Scheduled backups cada 6h"]
            B3["Latest backup symlink"]
            B4["Auto-recovery from latest"]
        end

        subgraph FS["Filesystem Layout"]
            direction TB
            subgraph DataDir["/var/lib/ebpf-blockchain/{hostname}/"]
                D1["BLOCKING_STORE<br/>(blocks, txs, state, consensus)"]
                D2["PEERSTORE_DB<br/>(peers, addresses, sybil)"]
                D3["PROCESSED_DB<br/>(nonces, replay protection)"]
                D4["identity.key<br/>(Ed25519 keypair)"]
            end

            subgraph Backups["/var/lib/ebpf-blockchain/backups/{hostname}/"]
                BP1["2026-01-15T10:00:00Z/"]
                BP2["2026-01-15T16:00:00Z/"]
                BP3["latest → 2026-01-15T16:00:00Z/"]
            end
        end
    end

    AppAPI --> RocksDB --> Backup
    RocksDB --> FS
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

```mermaid
flowchart LR
    subgraph Schedule["Cada 6 horas (00:00, 06:00, 12:00, 18:00)"]
        direction TB
        S1["1. Crear timestamp: 2026-01-15T10:00:00Z"]
        S2["2. Backup dir: backups/{hostname}/{timestamp}/"]
        S3["3. RocksDB backup_to_dir()"]
        S4["4. Actualizar symlink latest"]
        S5["5. Cleanup: mantener últimos 7 backups"]
        S6["6. backup_created_total.inc()"]
    end

    S1 --> S2 --> S3 --> S4 --> S5 --> S6
    style S6 fill:#4caf50,color:#fff
```

### Recovery Process

```mermaid
flowchart TD
    Start["Nodo inicia → init_db()"] --> Check{"¿data_path existe?"}

    Check -->|SÍ| OpenDB["Abrir RocksDB normalmente"]
    Check -->|NO| FindBackup["Buscar backup más reciente"]

    FindBackup --> Latest["backups/{hostname}/latest"]
    Latest --> Restore["Restaurar desde latest"]
    Restore --> OpenRestored["Abrir RocksDB con datos restaurados"]
    OpenRestored --> Verify["Verificar latest_height vs último checkpoint"]

    style OpenDB fill:#4caf50,color:#fff
    style Verify fill:#4caf50,color:#fff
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
