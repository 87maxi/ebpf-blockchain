# System Architecture

Arquitectura completa del sistema eBPF Blockchain, organizado en 5 capas con defensa en profundidad. Incluye diagramas UML de componentes, secuencia y estados.

---

## Diagrama de Arquitectura General

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                        CLIENT / EXTERNAL                                   │
│   (Block Generator, Simulation Tool, curl/HTTP clients, Grafana UI)        │
└──────────────────────────────┬──────────────────────────────────────────────┘
                                │ HTTP/WS/P2P
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 4: API GATEWAY (user-space · Rust · Axum)                            │
│  ┌──────────────────────────────────────────────────────────────────────┐   │
│  │  Server 1: REST API + WebSocket (puerto 9091/9092)                   │   │
│  │  Server 2: Prometheus Metrics (puerto 9090)                          │   │
│  │                                                                      │   │
│  │  Endpoints: /health · /api/v1/* · /metrics · /rpc · /ws              │   │
│  └──────────────────────────────────────────────────────────────────────┘   │
└──────────────────────────────┬──────────────────────────────────────────────┘
                                │ Arc<NodeState> + channels
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 3: CORE / BUSINESS LOGIC (Tokio async runtime)                       │
│  ┌────────────┐  ┌────────────┐  ┌────────────┐  ┌────────────┐           │
│  │ Consensus  │  │ P2P Swarm  │  │ Security   │  │ Hot Reload │           │
│  │ (PoS)      │  │ (libp2p)   │  │ Modules    │  │ Manager    │           │
│  └────────────┘  └────────────┘  └────────────┘  └────────────┘           │
│  ┌────────────┐  ┌────────────┐                                           │
│  │ Block Gen  │  │ Sync       │                                           │
│  │ & Quorum   │  │ (Request   │                                           │
│  └────────────┘  │ Response)  │                                           │
│                  └────────────┘                                           │
└──────────────────────────────┬──────────────────────────────────────────────┘
                                │ Arc<DB>
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 2: STORAGE (RocksDB embebido)                                          │
│  ┌──────────────────────────────────────────────────────────────────────┐   │
│  │  LSM-tree · SNAPPY compression · Backup cada 6h · Auto-recovery     │   │
│  └──────────────────────────────────────────────────────────────────────┘   │
└──────────────────────────────┬──────────────────────────────────────────────┘
                                │ Aya framework (syscalls: bpf(), perf_event_open)
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 1: KERNEL (eBPF via Aya 0.13.1)                                       │
│  ┌─────────────────┐  ┌─────────────────┐  ┌──────────────────────────┐   │
│  │ XDP Program     │  │ KProbes         │  │ Ringbuf (commented out)  │   │
│  │ · Whitelist     │  │ · netif_recv    │  │ · LatencyEvent (1MB)     │   │
│  │ · Blacklist     │  │   skb_hook      │  │ · PacketEvent (1MB)      │   │
│  │ · LPM Trie      │  │ · napi_consume  │  │                          │   │
│  │   (IP match)    │  │   skb_hook      │  │                          │   │
│  └─────────────────┘  └─────────────────┘  └──────────────────────────┘   │
│  Maps: NODES_WHITELIST | NODES_BLACKLIST | LATENCY_STATS | START_TIMES    │
└─────────────────────────────────────────────────────────────────────────────┘
                                │
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  HARDWARE / VIRTUAL — LXC Containers (Ubuntu 22.04)                         │
│  Bridge lxdbr1: 192.168.2.0/24 · 2 CPU · 4GiB RAM por nodo                 │
│  7 nodos: 3 validators + 2 victims + 2 attackers                           │
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Diagrama de Componentes UML

```
┌─────────────────────────────────────────────────────────────────────────┐
│                         Main (main.rs:455)                              │
│                                                                         │
│  ┌─────────────────┐    ┌──────────────────┐    ┌──────────────────┐   │
│  │ config/         │    │ ebpf/            │    │ db/              │   │
│  │ ────────────────│    │ ──────────────── │    │ ──────────────── │   │
│  │ Opt             │    │ EbpfHotReloadMgr │    │ RocksDB wrapper  │   │
│  │ NodeState       │◄───│ load_binary()    │    │ schedule_backups │   │
│  │ NodeConfig      │    │ load()           │    │ init_db()        │   │
│  │ Block           │    │ attach_all()     │    │ get_data_dir()   │   │
│  │ Transaction     │    │ programs.rs      │    │ backup.rs        │   │
│  │ Vote / SignedVote│   │ loader.rs        │    │ rocksdb.rs       │   │
│  │ SlashingEvent   │    │ maps.rs          │    │                  │   │
│  │ Checkpoint      │    │ metrics.rs       │    │                  │   │
│  │ NetworkMessage  │    └──────────────────┘    └──────────────────┘   │
│  └─────────────────┘                                                    │
│         │                               ┌──────────────────┐           │
│         └──────────────────────────────►│ security/        │           │
│                                          │ ──────────────── │           │
│  ┌─────────────────┐    ┌────────────────┤ ReplayProtection │           │
│  │ p2p/            │    │                │ SybilProtection  │           │
│  │ ────────────────│    │                │ EclipseProtection│           │
│  │ Swarm           │    │                │ PeerStore        │           │
│  │ Behaviour       │    │                └──────────────────┘           │
│  │ Event Loop      │    │                ┌──────────────────┐           │
│  │ Sync Protocol   │    │                │ metrics/         │           │
│  └─────────────────┘    │                │ ──────────────── │           │
│         │                │                │ Prometheus       │           │
│  ┌─────────────────┐    │                │ 50+ metrics      │           │
│  │ api/            │    │                └──────────────────┘           │
│  │ ────────────────│    │                ┌──────────────────┐           │
│  │ Router          │    │                │ ebpf-node-ebpf/  │           │
│  │ health.rs       │    │                │ ──────────────── │           │
│  │ node.rs         │    │                │ xdp.rs           │           │
│  │ network.rs      │    │                │ kprobes.rs       │           │
│  │ transactions.rs │    │                │ ringbuf.rs       │           │
│  │ blocks.rs       │    │                │ maps.rs          │           │
│  │ security.rs     │    │                │ (kernel space)   │           │
│  │ metrics.rs      │    │                └──────────────────┘           │
│  │ ws.rs           │    │                ┌──────────────────┐           │
│  │ rpc.rs          │    │                │ ebpf-node-common │           │
│  │ ebpf.rs         │    │                │ (shared types)   │           │
│  │ responses.rs    │    │                └──────────────────┘           │
│  └─────────────────┘    └─────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────────┘
```

---

## Diagrama de Secuencia UML: Propuesta de Transacción

```
Client          API (Axum)        Event Loop        Security          RocksDB        P2P Gossipsub
  │                 │                 │                │                 │                 │
  │ POST /tx        │                 │                │                 │                 │
  │────────────────►│                 │                │                 │                 │
  │                 │ create_tx()     │                │                 │                 │
  │                 │─────────────────┴────────┐      │                 │                 │
  │                 │                          │      │                 │                 │
  │                 │                   validate │      │                 │                 │
  │                 │                           │      │                 │                 │
  │                 │                  ┌────────┴──────┘                 │                 │
  │                 │                  │ ReplayProtection                │                 │
  │                 │                  │ · nonce validation              │                 │
  │                 │                  │ · is_processed check            │                 │
  │                 │                  │ · timestamp check               │                 │
  │                 │                  └────────┬────────┐              │                 │
  │                 │                           │        │              │                 │
  │                 │  ◄── 201 Accepted        │        │              │                 │
  │                 │  ◄── tx_id               │        │              │                 │
  │                 │◄─────────────────────────┘        │              │                 │
  │◄────────────────│                                 │              │                 │
  │ 201 Created     │                                 │              │                 │
  │                 │                 │                │              │                 │
  │                 │   handle_tx_proposal()            │              │                 │
  │                 │                 │                │              │                 │
  │                 │                 │  TxProposal    │              │                 │
  │                 │                 │───────────────►│              │                 │
  │                 │                 │                │              │                 │
  │                 │                 │                │  publish()   │                 │
  │                 │                 │                │─────────────►│                 │
  │                 │                 │                │              │  Broadcast      │
  │                 │                 │                │              │  Gossipsub msg  │
```

---

## Diagrama de Secuencia UML: Filtrado XDP

```
Network Packet     XDP Program       NODES_BLACKLIST   NODES_WHITELIST   Host Stack
      │               │                      │                   │            │
      │  Ethernet     │                      │                   │            │
      │──► parse      │                      │                   │            │
      │               │  Ethernet header     │                   │            │
      │               │──► IPv4 header       │                   │            │
      │               │                      │                   │            │
      │               │  lookup(src_ip)      │                   │            │
      │               │──────► LPM Trie      │                   │            │
      │               │                      │                   │            │
      │               │  Found? ───YES──► XDP_DROP ───────────────────► discard│
      │               │                      │                   │            │
      │               │  NO ─► lookup(src_ip)│                   │            │
      │               │──────► LPM Trie      │                   │            │
      │               │                      │                   │            │
      │               │  Found? ───YES──► continue ──────────────►│            │
      │               │                      │                   │            │
      │               │  NO ───────────► XDP_DROP ───────────────────────────►│
      │               │                      │                   │            │
      │               │  XDP_PASS ────────────────────────────────────────────►│
      │               │                      │                   │   process    │
```

---

## Diagrama de Secuencia UML: Consenso PoS

```
Validator 1         Validator 2         Validator 3         RocksDB
    │                   │                   │                   │
    │  Recibe TxProposal│                   │                   │
    │◄─────────────────├───────────────────┤                   │
    │                   │                   │                   │
    │  validate_nonce() │                   │                   │
    │  validate_ts()    │                   │                   │
    │  is_processed()   │                   │                   │
    │                   │                   │                   │
    │  Create Vote + Sign(Ed25519)          │                   │
    │  Publish SignedVote                     │                   │
    │────────────────────────────────────────►│                   │
    │                   │  Verify Ed25519     │                   │
    │                   │  store vote in DB   │                   │
    │                   │  Publish vote ─────────────────────────►│
    │                   │                   │  Verify Ed25519   │
    │                   │                   │  store vote in DB │
    │  Recibe votes     │  Recibe votes     │                   │
    │  count quorum     │  count quorum     │                   │
    │                   │                   │                   │
    │  2/3 alcanzado?   │  2/3 alcanzado?   │                   │
    │  ───YES──► create_block()              │                   │
    │                 │  ───YES──► create_block()                │
    │                 │                   │                       │
    │  Store block    │  Store block      │  Store block         │
    │  Update height  │  Update height    │  Update height       │
    │─────────────────┼──────────────────►│                       │
    │  Checkpoint cada 100 blocks            │                       │
```

---

## Diagrama de Estados UML: NodeState

```
┌─────────────────────────────────────────────────────────────────┐
│                    NodeState State Machine                       │
│                                                                  │
│  [INITIALIZING]                                                  │
│    │                                                             │
│    ├─ load identity keypair                                     │
│    ├─ init DB + backups                                         │
│    ├─ load eBPF programs                                        │
│    ├─ init P2P swarm                                            │
│    ├─ init genesis block                                        │
│    ├─ init security modules                                     │
│    └─ bootstrap Kademlia                                        │
│         │                                                       │
│         ▼                                                       │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                   RUNNING                                │   │
│  │                                                          │   │
│  │  ┌───────────┐  ┌────────────┐  ┌────────────────────┐  │   │
│  │  │ API_SERVER │  │ P2P_EVENT  │  │ METRICS_SERVER     │  │   │
│  │  │ :9091/9092 │  │ LOOP       │  │ :9090              │  │   │
│  │  │ · REST     │  │ · Gossip   │  │ · Prometheus       │  │   │
│  │  │ · WS       │  │ · Kad DHT  │  │ · 50+ metrics      │  │   │
│  │  │ · RPC      │  │ · Sync     │  │                    │  │   │
│  │  │ · Health   │  │ · Consensus│  │                    │  │   │
│  │  └───────────┘  └────────────┘  └────────────────────┘  │   │
│  │                                                          │   │
│  │  Concurrent tasks:                                       │   │
│  │  · Tx proposal handling                                  │   │
│  │  · Vote validation + Ed25519 verification                │   │
│  │  · Block creation + persistence                          │   │
│  │  · Replay/Sybil/Eclipse protection                       │   │
│  │  · eBPF hot reload watching                              │   │
│  │  · Backup scheduling                                     │   │
│  └──────────────────────────────────────────────────────────┘   │
│         │                                                       │
│         ├─ SIGTERM / SIGINT                                     │
│         │                                                       │
│         ▼                                                       │
│  [SHUTDOWN]                                                      │
│    │                                                             │
│    ├─ stop event loop                                           │
│    ├─ close DB                                                  │
│    ├─ detach eBPF programs                                      │
│    └─ done                                                      │
└─────────────────────────────────────────────────────────────────┘
```

---

## Diagrama de Secuencia UML: Hot Reload

```
File Watcher      HotReload Manager        Cargo Build        eBPF Loader
      │                   │                      │                  │
      │  file changed     │                      │                  │
      │──────────────────►│                      │                  │
      │                   │ detach_all()         │                  │
      │                   │─────────────────────►│                  │
      │                   │                      │ cargo build      │
      │                   │                      │─────────────────►│
      │                   │                      │ ELF binary       │
      │                   │◄─────────────────────┤                  │
      │                   │ load_new_binary()    │                  │
      │                   │────────────────────────────────────────►│
      │                   │ attach_all()         │                  │
      │                   │────────────────────────────────────────►│
      │                   │                      │                  │
      │                   │ HOT_RELOAD_SUCCESS   │                  │
      │                   │ .inc()               │                  │
```

---

## Principios de Diseño

### Defense in Depth (5 Capas)

```
CAPA 5: APPLICATION (Consensus)
  · Slashing por double-vote
  · Quorum 2/3 requerido
  · Validación de firmas Ed25519
  │
CAPA 4: NETWORK (P2P)
  · Anti-eclipse (diversidad de IPs)
  · mDNS local discovery
  · Rate limiting por peer
  │
CAPA 3: HOST (Security Modules)
  · Replay Protection (nonce incremental)
  · Sybil Protection (máx 3 conexiones/IP)
  · Peer Store (direcciones persistentes)
  │
CAPA 2: KERNEL (eBPF/XDP)
  · Blacklist LPM Trie (descarte a nivel driver)
  · Whitelist LPM Trie (solo peers autorizados)
  │
CAPA 1: HARDWARE (LXC)
  · Aislamiento de containers
  · Network namespace dedicado
```

### Separación de Servidores

| Servicio | Puerto | Protocolo | Propósito |
|---|---|---|---|
| REST API + WS | 9091 / 9092 | HTTP/WS | API endpoints + eventos reales |
| Prometheus Metrics | 9090 | HTTP | Scraping de métricas (servidor separado para no interferir) |
| P2P TCP | 50000 | TCP | libp2p transporte |
| P2P QUIC | 50001 | QUIC (UDP) | libp2p transporte |
| P2P mDNS | 5353 | UDP | Discovery local |

### Topología de Nodos

| Nodo | IP | Rol | Config |
|---|---|---|---|
| ebpf-node-1 | 192.168.2.210 | Validator 1 | Seguridad completa |
| ebpf-node-2 | 192.168.2.211 | Validator 2 | Seguridad completa |
| ebpf-node-3 | 192.168.2.212 | Validator 3 | Seguridad completa |
| ebpf-victim-1 | 192.168.2.220 | Victim | Seguridad reducida |
| ebpf-victim-2 | 192.168.2.221 | Victim | Seguridad reducida |
| ebpf-attacker-1 | 192.168.2.230 | Attacker | Herramientas de ataque |
| ebpf-attacker-2 | 192.168.2.231 | Attacker | Herramientas de ataque |

---

## Flujo de Datos: Bloque Completo

```
[Transacción] → [API POST /tx] → [Replay Protection: nonce + timestamp + dedup]
                                                           │
                                                    [Validado OK]
                                                           │
                                                    [Sign Vote + Ed25519]
                                                           │
                                                    [Gossipsub Broadcast]
                                                           │
                                          ┌────────────────┼────────────────┐
                                          ▼                ▼                ▼
                                   [Node A recibe]  [Node B recibe]  [Node C recibe]
                                          │                │                │
                                   [Verify Ed25519] [Verify Ed2v219] [Verify Ed25519]
                                          │                │                │
                                   [Count vote]    [Count vote]     [Count vote]
                                          │                │                │
                                          └────────────────┼────────────────┘
                                                           │
                                                  [Quorum 2/3 alcanzado?]
                                                           │
                                                     ───YES──┐
                                                             │
                                                  [create_block(transactions)]
                                                             │
                                                  [SHA-256 hash + persist DB]
                                                             │
                                                  [Proposer rotation: height % N]
                                                             │
                                                  [Checkpoint cada 100 blocks?]
                                                     ───YES──► [save checkpoint]
                                                             │
                                                  [Notify WebSocket clients]
                                                             │
                                                  [Update Prometheus metrics]
```

---

## Referencias

- [ARCHITECTURE.md](../ARCHITECTURE.md)
- [Architecture Audit Report](../ARCHITECTURE-AUDIT-REPORT.md)
- [Comprehensive Project Analysis](../COMPREHENSIVE-PROJECT-ANALYSIS.md)
- [Deep System Analysis](../ANALISIS_PROFUNDO_SISTEMA.md)
- [ADR-001: Rust Implementation](../adr/001-rust-implementation.md)
- [ADR-002: Consensus Algorithm](../adr/002-consensus-algorithm.md)
- [ADR-003: eBPF for Security](../adr/003-ebpf-for-security.md)
- [ADR-005: libp2p Networking](../adr/005-libp2p-networking.md)
- [ADR-006: Observability Stack](../adr/006-observability-stack.md)
