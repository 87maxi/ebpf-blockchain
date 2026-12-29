# Module Overview

Vista completa de todos los módulos del sistema eBPF Blockchain, su ubicación, responsabilidad y relaciones.

---

## Estructura del Workspace

```
ebpf-blockchain/
│
├── ebpf-node/                          # NODO PRINCIPAL (3 crates Rust)
│   ├── Cargo.toml                      # Workspace root
│   ├── ebpf-node/                      # Crates principal (user-space)
│   │   ├── Cargo.toml
│   │   ├── build.rs
│   │   └── src/
│   │       ├── main.rs                 # Entry point
│   │       ├── config/                 # Configuración CLI y tipos de datos
│   │       ├── ebpf/                   # Gestión de programas eBPF
│   │       ├── api/                    # API REST + WebSocket (11 módulos)
│   │       ├── p2p/                    # Networking P2P (libp2p)
│   │       ├── security/               # Módulos de seguridad (4 módulos)
│   │       ├── db/                     # Storage RocksDB
│   │       ├── metrics/                # Prometheus metrics
│   │       └── tests/                  # Tests integrados
│   ├── ebpf-node-ebpf/                 # eBPF kernel-space (no_std)
│   │   ├── Cargo.toml
│   │   ├── rust-toolchain.toml
│   │   └── src/
│   │       ├── main.rs                 # Entry eBPF
│   │       ├── lib.rs
│   │       └── programs/               # Programas eBPF
│   │           ├── mod.rs
│   │           ├── xdp.rs              # XDP filtering
│   │           ├── kprobes.rs          # KProbe latency tracking
│   │           ├── ringbuf.rs          # Ring buffer events
│   │           └── maps.rs             # Kernel maps definitions
│   └── ebpf-node-common/               # Tipos compartidos
│       └── src/lib.rs
│
├── monitoring/                          # STACK DE OBSERVABILIDAD
│   ├── docker-compose.yml              # 8 servicios
│   ├── prometheus/                     # Prometheus + Alertmanager
│   ├── grafana/                        # Dashboards + provisioning
│   ├── loki/                           # Log aggregation
│   ├── promtail/                       # Log collector
│   └── tempo/                          # Distributed tracing
│
├── ansible/                             # INFRAESTRUCTURA / DESPLIEGUE
│   ├── inventory/                      # hosts.yml + group_vars
│   ├── playbooks/                      # 14 playbooks
│   ├── roles/                          # 4 roles
│   └── ansible.cfg
│
├── tools/                               # HERRAMIENTAS
│   ├── ebpf-simulation/               # Simulador de tráfico + ataques
│   ├── block-generator/               # Generador de transacciones
│   └── block-monitor/                 # Monitor de bloques web
│
├── scripts/                             # SCRIPTS DE OPERACIÓN
│   ├── deploy.sh                       # Despliegue completo
│   ├── backup.sh                       # Backup automatizado
│   ├── restore.sh                      # Restore desde backup
│   ├── live-logs.sh                    # Visualizador de logs en vivo
│   ├── verify-log-pipeline.sh          # Verificación pipeline logs
│   └── configure-lxd-ports.sh          # Exposición de puertos LXD
│
├── services/                            # SERVICIOS SYSTEMD
│   ├── ebpf-blockchain-node{1,2,3}.service
│   ├── start-local-nodes.sh
│   └── stop-local-nodes.sh
│
├── docs/                                # DOCUMENTACIÓN
│   ├── ARCHITECTURE.md
│   ├── API.md
│   ├── DEPLOYMENT.md
│   ├── OPERATIONS.md
│   ├── openapi.yml
│   └── adr/                            # 6 Architecture Decision Records
│       ├── 001-rust-implementation.md
│       ├── 002-consensus-algorithm.md
│       ├── 003-ebpf-for-security.md
│       ├── 004-rocksdb-storage.md
│       ├── 005-libp2p-networking.md
│       └── 006-observability-stack.md
│
└── .github/                             # CI/CD
    ├── workflows/
    │   ├── ci.yml
    │   └── ci-cd.yml
    └── scripts/
        └── test-pipeline.sh
```

---

## Mapa de Módulos e Interdependencias

```
                        ┌─────────────────────┐
                        │    main.rs          │
                        │  (Entry Point)      │
                        └──────────┬──────────┘
                                   │
          ┌────────────────────────┼────────────────────────┐
          │                        │                        │
  ┌───────▼────────┐   ┌─────────▼─────────┐   ┌──────────▼──────────┐
  │  config/       │   │    ebpf/          │   │     db/             │
  │  ─────────────  │   │  ───────────────  │   │  ──────────────────  │
  │  CLI parsing   │   │  Loader           │   │  RocksDB wrapper    │
  │  Data types    │   │  Programs         │   │  Backup/recovery    │
  │  (Tx, Block,   │   │  Hot Reload       │   │                     │
  │   Vote, etc.)  │   │  Metrics (EBPF)   │   │                     │
  └────────────────┘   └───────────────────┘   └─────────────────────┘
          │                        │                        │
          └────────────────────────┼────────────────────────┘
                                   │
          ┌────────────────────────┼────────────────────────┐
          │                        │                        │
  ┌───────▼────────┐   ┌─────────▼─────────┐   ┌──────────▼──────────┐
  │   p2p/         │   │  security/        │   │  metrics/           │
  │  ─────────────  │   │  ───────────────  │   │  ──────────────────  │
  │  Swarm         │   │  Replay Protect   │   │  Prometheus export  │
  │  Gossipsub     │   │  Sybil Protect    │   │  50+ metrics        │
  │  Kademlia DHT  │   │  Eclipse Protect  │   │                     │
  │  Sync Protocol │   │  Peer Store       │   │                     │
  └────────────────┘   └───────────────────┘   └─────────────────────┘
                                   │
          ┌────────────────────────┼────────────────────────┐
          │                        │                        │
  ┌───────▼────────┐   ┌─────────▼─────────┐   ┌──────────▼──────────┐
  │   api/         │   │ consensus logic   │   │  ebpf-node-ebpf     │
  │  ─────────────  │   │  (inline in       │   │  ──────────────────  │
  │  REST (Axum)   │   │   main.rs +       │   │  XDP (xdp.rs)      │
  │  WebSocket     │   │   config/node.rs) │   │  KProbes (kprobes)  │
  │  Metrics       │   │  Block generation │   │  Ringbuf (ringbuf)  │
  │  RPC           │   │  Quorum (2/3)     │   │  Maps (maps.rs)     │
  │  Health        │   │  Ed25519 signing  │   │  (kernel space)     │
  │  Node/Net/Tx   │   │  Slashing         │   │                     │
  │  /Security     │   └───────────────────┘   └─────────────────────┘
  └────────────────┘
```

---

## Catálogo de Módulos

### ebpf-node/ebpf-node/ (User-space · Rust)

| Módulo | Archivos | Responsabilidad | Puerto/Interface |
|---|---|---|---|
| **main.rs** | `src/main.rs` | Entry point, orquesta todos los subsistemas | — |
| **config/** | `config/{mod,cli,node}.rs` | CLI parsing, tipos de datos (Tx, Block, Vote, etc.) | — |
| **ebpf/** | `ebpf/{mod,loader,programs,maps,metrics,hot_reload}.rs` | Carga, gestión y hot-reload de programas eBPF | — |
| **api/router.rs** | `api/router.rs` | Ensambla router Axum con todos los endpoints | `:8080/:9091` |
| **api/health.rs** | `api/health.rs` | Endpoint `/health` — checks de servicio, DB, red, consenso | `GET /health` |
| **api/node.rs** | `api/node.rs` | Info del nodo (ID, versión, peers, blocks, stake) | `GET /api/v1/node/info` |
| **api/network.rs** | `api/network.rs` | Gestión de peers y configuración de red | `GET/PUT /api/v1/network/*` |
| **api/transactions.rs** | `api/transactions.rs` | Creación y consulta de transacciones | `POST/GET /api/v1/transactions` |
| **api/blocks.rs** | `api/blocks.rs` | Consulta de bloques por height y latest | `GET /api/v1/blocks/*` |
| **api/security.rs** | `api/security.rs` | Blacklist/whitelist management | `GET/PUT /api/v1/security/*` |
| **api/metrics.rs** | `api/metrics.rs` | Export Prometheus metrics | `GET /metrics` |
| **api/ws.rs** | `api/ws.rs` | WebSocket para eventos en tiempo real | `WS /ws` |
| **api/rpc.rs** | `api/rpc.rs` | Endpoint JSON-RPC | `POST /rpc` |
| **api/ebpf.rs** | `api/ebpf.rs` | Gestión de programas eBPF vía API | `GET/PUT /api/v1/ebpf/*` |
| **p2p/swarm.rs** | `p2p/{swarm,behaviour,sync,event_loop}.rs` | libp2p swarm, Gossipsub, Kademlia, transporte | `TCP:50000, QUIC:50001` |
| **security/replay.rs** | `security/replay.rs` | Anti-replay: validación incremental de nonces | RocksDB |
| **security/sybil.rs** | `security/sybil.rs` | Anti-Sybil: máx 3 conexiones por IP | RocksDB |
| **security/eclipse.rs** | `security/eclipse.rs` | Anti-eclipse: detección de diversificación de IPs | RocksDB |
| **security/peer_store.rs** | `security/peer_store.rs` | Libro de direcciones persistente de peers | RocksDB |
| **db/rocksdb.rs** | `db/rocksdb.rs` | Wrapper RocksDB con backup automático | `/var/lib/ebpf-blockchain/` |
| **db/backup.rs** | `db/backup.rs` | Backup programado cada 6h con recovery | — |
| **metrics/prometheus.rs** | `metrics/prometheus.rs` | 50+ métricas Prometheus categorizadas | `GET /metrics` |
| **metrics/system.rs** | `metrics/system.rs` | Métricas del sistema (CPU, RAM, threads) | `GET /metrics` |

### ebpf-node/ebpf-node-ebpf/ (Kernel-space · no_std)

| Módulo | Archivos | Responsabilidad |
|---|---|---|
| **xdp.rs** | `programs/xdp.rs` | XDP filtering: whitelist/blacklist LPM trie, microsegundos |
| **kprobes.rs** | `programs/kprobes.rs` | KProbes: latencia `netif_receive_skb` → `napi_consume_skb` |
| **ringbuf.rs** | `programs/ringbuf.rs` | Ring buffers: LatencyEvent, PacketEvent (1MB cada uno) |
| **maps.rs** | `programs/maps.rs` | Mapas del kernel: WHITELIST, BLACKLIST, LATENCY_STATS, START_TIMES |

### monitoring/ (Observabilidad · Docker Compose)

| Servicio | Archivo | Puerto | Responsabilidad |
|---|---|---|---|
| **Prometheus** | `prometheus/prometheus.yml` | `:9090` | Scraping de métricas, alertas (22 rules) |
| **Alertmanager** | `prometheus/alertmanager.yml` | `:9093` | Routing de alertas (critical/warning) |
| **Grafana** | `grafana/provisioning/` | `:3000` | 12 dashboards, 3 datasources provisionados |
| **Loki** | `loki/loki-config.yml` | `:3100` | Agregación de logs, retención 7d |
| **Promtail** | `promtail/promtail-config.yml` | `:9080` | Colección logs (JSON, Docker, journald, Prometheus) |
| **Tempo** | `tempo/tempo-config.yml` | `:3200` | Distributed tracing (OTLP) |
| **Node Exporter** | Docker Compose | `:9100` | Métricas del sistema (CPU, RAM, disco, red) |
| **EBPF Log Forwarder** | `promtail/Dockerfile.log-forwarder` | — | Scrap SSH de logs eBPF remotos |

### ansible/ (Despliegue · Automatización)

| Playbook | Archivo | Responsabilidad |
|---|---|---|
| **deploy_cluster** | `playbooks/deploy_cluster.yml` | Despliegue completo del clúster (8 pasos) |
| **deploy** | `playbooks/deploy.yml` | Despliegue de nodo individual |
| **deploy_attacker** | `playbooks/deploy_attacker.yml` | Configuración de nodos attacker |
| **deploy_victim** | `playbooks/deploy_victim.yml` | Configuración de nodos victim |
| **health_check** | `playbooks/health_check.yml` | Verificación extendida de salud |
| **validate_network** | `playbooks/validate_network.yml` | Validación de conectividad attacker↔victim |
| **validate_lab** | `playbooks/validate_lab.yml` | Validación completa del laboratorio |
| **backup** | `playbooks/backup.yml` | Backup de todos los nodos |
| **rollback** | `playbooks/rollback.yml` | Rollback de versión anterior |
| **disaster_recovery** | `playbooks/disaster_recovery.yml` | Recovery en 6 fases |
| **factory_reset** | `playbooks/factory_reset.yml` | Reset completo de nodos |
| **fix_network** | `playbooks/fix_network.yml` | Reparación de conectividad |
| **rebuild_and_restart** | `playbooks/rebuild_and_restart.yml` | Reconstrucción y reinicio |
| **setup_ebpf_nodes** | `playbooks/setup_ebpf_nodes.yml` | Configuración específica eBPF |

### tools/ (Herramientas)

| Herramienta | Ubicación | Responsabilidad |
|---|---|---|
| **ebpf-simulation** | `tools/ebpf-simulation/` | Simulador de tráfico realista + ataques (Sybil, DDoS, Replay, DoubleSpend) |
| **block-generator** | `tools/block-generator/` | Generador de transacciones con métricas Prometheus |
| **block-monitor** | `tools/block-monitor/` | Dashboard web para monitoreo de bloques |

---

## Tipos de Datos Principales

```rust
// Definidos en: ebpf-node/src/config/node.rs

Transaction {
    id: String,           // SHA-256 hash de la transacción
    data: Vec<u8>,        // Payload arbitrario
    nonce: u64,           // Counter incremental por sender
    timestamp: u64        // Unix timestamp
}

Block {
    height: u64,                      // Altura en la chain
    hash: [u8; 32],                   // SHA-256
    parent_hash: [u8; 32],            // Hash del bloque anterior
    proposer: PublicKey,              // Identidad del proponente
    timestamp: u64,
    transactions: Vec<Transaction>,   // Lista de tx incluidas
    quorum_votes: Vec<SignedVote>,    // Votos del quorum 2/3
    total_validators: u64             // Total de validators activos
}

SignedVote {
    vote: Vote,
    signature: Signature,             // Ed25519
}

Vote {
    tx_id: String,
    voter_id: PublicKey,
    validator_id: PublicKey,
    timestamp: u64
}

SlashingEvent {
    validator_id: PublicKey,
    block_height: u64,
    reason: SlashingReason,           // DOUBLE_VOTE, OFFLINE, etc.
    timestamp: u64,
    evidence: Vec<u8>
}
```

---

## Métricas Categorizadas (50+)

| Categoría | Cantidad | Ejemplos |
|---|---|---|
| **eBPF** | 8 | `xdp_packets_processed`, `xdp_packets_dropped`, `ebpf_blacklist_size` |
| **Network** | 10 | `network_latency_p50`, `p2p_messages_received_total`, `p2p_peers_connected` |
| **Consensus** | 8 | `blocks_proposed_total`, `consensus_rounds_total`, `slashing_events_total` |
| **Transactions** | 8 | `transactions_processed_total`, `tx_queue_size`, `tx_replay_rejected` |
| **P2P** | 4 | `p2p_connections_total`, `p2p_peers_identified_total` |
| **Database** | 4 | `db_operations_total`, `db_write_rate`, `db_size_bytes` |
| **System** | 4 | `node_memory_usage_bytes`, `node_uptime_seconds`, `node_thread_count` |
| **Security** | 3 | `security_threat_score`, `security_blacklist_size`, `security_vote_validation_failures` |
| **Consensus Integrity** | 4 | `consensus_fork_events`, `consensus_finality_checkpoints` |
| **Network Attack Surface** | 4 | `network_suspicious_connections`, `network_peer_score` |

---

## Referencias

- [ARCHITECTURE.md](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ARCHITECTURE.md)
- [API.md](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/API.md)
- [ADR-001: Rust Implementation](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/001-rust-implementation.md)
- [ADR-002: Consensus Algorithm](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/002-consensus-algorithm.md)
- [ADR-003: eBPF for Security](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/003-ebpf-for-security.md)
- [ADR-004: RocksDB Storage](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/004-rocksdb-storage.md)
- [ADR-005: libp2p Networking](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/005-libp2p-networking.md)
- [ADR-006: Observability Stack](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/006-observability-stack.md)
- [Deep System Analysis](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ANALISIS_PROFUNDO_SISTEMA.md)
