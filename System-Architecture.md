# System Architecture

Arquitectura completa del sistema eBPF Blockchain, organizado en 5 capas con defensa en profundidad. Incluye diagramas UML de componentes, secuencia y estados.

---

## Diagrama de Arquitectura General

```mermaid
graph TB
    subgraph External["CLIENT / EXTERNAL"]
        direction TB
        Ext["Block Generator, Simulation Tool, curl/HTTP, Grafana UI"]
    end

    subgraph Layer4["CAPA 4: API GATEWAY (user-space · Rust · Axum)"]
        direction TB
        S1["Server 1: REST API + WebSocket<br/>:9091 / :9092"]
        S2["Server 2: Prometheus Metrics<br/>:9090"]
        EP["Endpoints: /health · /api/v1/* · /metrics · /rpc · /ws"]
    end

    subgraph Layer3["CAPA 3: CORE / BUSINESS LOGIC (Tokio async runtime)"]
        direction LR
        Consensus["Consensus (PoS)"]
        P2P["P2P Swarm (libp2p)"]
        Security["Security Modules"]
        HotReload["Hot Reload Manager"]
        BlockGen["Block Gen & Quorum"]
        Sync["Sync (Request Response)"]
    end

    subgraph Layer2["CAPA 2: STORAGE (RocksDB embebido)"]
        DB["LSM-tree · SNAPPY · Backup 6h · Auto-recovery"]
    end

    subgraph Layer1["CAPA 1: KERNEL (eBPF via Aya 0.13.1)"]
        direction TB
        XDP["XDP Program<br/>· Whitelist<br/>· Blacklist<br/>· LPM Trie"]
        KProbes["KProbes<br/>· netif_recv_skb<br/>· napi_consume_skb"]
        Ringbuf["Ringbuf<br/>· LatencyEvent 1MB<br/>· PacketEvent 1MB"]
        Maps["Maps: WHITELIST · BLACKLIST<br/>LATENCY_STATS · START_TIMES"]
    end

    subgraph Hardware["HARDWARE / VIRTUAL — LXC Containers"]
        LXC["Ubuntu 22.04<br/>Bridge lxdbr1: 192.168.2.0/24<br/>2 CPU · 4GiB RAM<br/>7 nodos: 3 validators + 2 victims + 2 attackers"]
    end

    Ext -->|"HTTP/WS/P2P"| Layer4
    Layer4 -->|"Arc&lt;NodeState&gt; + channels"| Layer3
    Layer3 -->|"Arc&lt;DB&gt;"| Layer2
    Layer2 -->|"bpf() perf_event_open"| Layer1
    Layer1 --> Hardware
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

```mermaid
graph TD
    Main["📁 Main (main.rs:455)<br/>Entry point, orquesta todos los subsistemas"]

    subgraph Config["config/"]
        Opt["Opt"]
        NodeState["NodeState"]
        NodeConfig["NodeConfig"]
        Block["Block"]
        Tx["Transaction"]
        Vote["Vote / SignedVote"]
        Slashing["SlashingEvent"]
        Checkpoint["Checkpoint"]
        NetMsg["NetworkMessage"]
    end

    subgraph Ebpf["ebpf/"]
        HotReload["EbpfHotReloadManager<br/>new(), watch(), on_file_change"]
        LoadBin["load_binary()"]
        Load["load()"]
        Attach["attach_all()"]
        Programs["programs.rs"]
        Loader["loader.rs"]
        Maps["maps.rs"]
        EbpfMetrics["metrics.rs"]
    end

    subgraph Db["db/"]
        RocksWrapper["RocksDB wrapper<br/>init_db(), get_data_dir()"]
        Backups["schedule_backups()"]
        BackupMod["backup.rs"]
        RocksDBMod["rocksdb.rs"]
    end

    subgraph P2P["p2p/"]
        Swarm["Swarm<br/>QUIC+TCP+TLS+Noise"]
        Behaviour["Behaviour<br/>Gossipsub+Kademlia+mDNS"]
        EventLoop["Event Loop<br/>856 líneas"]
        SyncProto["Sync Protocol<br/>Request-Response"]
    end

    subgraph API["api/"]
        Router["Router<br/>Router assembly"]
        Health["health.rs<br/>GET /health"]
        NodeMod["node.rs<br/>GET /api/v1/node/info"]
        NetworkMod["network.rs<br/>GET/PUT /api/v1/network/*"]
        TxMod["transactions.rs<br/>POST/GET /api/v1/transactions"]
        BlocksMod["blocks.rs<br/>GET /api/v1/blocks/*"]
        SecMod["security.rs<br/>GET/PUT /api/v1/security/*"]
        MetricsMod["metrics.rs<br/>GET /metrics"]
        WS["ws.rs<br/>WS /ws"]
        RPC["rpc.rs<br/>POST /rpc"]
        EbpfAPI["ebpf.rs<br/>GET/PUT /api/v1/ebpf/*"]
        Resp["responses.rs"]
    end

    subgraph Security["security/"]
        Replay["ReplayProtection<br/>nonce + timestamp"]
        Sybil["SybilProtection<br/>max 3 conn/IP"]
        Eclipse["EclipseProtection<br/>risk scoring"]
        PeerStore["PeerStore<br/>address book"]
    end

    subgraph Metrics["metrics/"]
        Prometheus["Prometheus<br/>50+ metrics<br/>prometheus.rs"]
        SystemM["system.rs<br/>CPU, RAM, threads"]
    end

    subgraph EbpfEBPF["ebpf-node-ebpf/ (kernel space)"]
        XDP["xdp.rs<br/>XDP filtering"]
        KProbes["kprobes.rs<br/>latency tracking"]
        Ringbuf["ringbuf.rs<br/>ring buffer events"]
        EbpfMaps["maps.rs<br/>kernel maps"]
    end

    subgraph Common["ebpf-node-common/"]
        Shared["shared types<br/>(no_std)"]
    end

    Main --> Config
    Main --> Ebpf
    Main --> Db
    Main --> P2P
    Main --> API
    Main --> Security
    Main --> Metrics
    Main --> EbpfEBPF
    Main --> Common

    Config -.-> |"shared types"| Ebpf
    Config -.-> |"shared types"| Db
    Config -.-> |"Arc&lt;NodeState&gt;"| Security
    Config -.-> |"Arc&lt;NodeState&gt;"| EbpfEBPF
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

```mermaid
sequenceDiagram
    participant Client
    participant API as API (Axum)
    participant Event as Event Loop
    participant Security as ReplayProtection
    participant RocksDB as RocksDB
    participant P2P as P2P Gossipsub

    Client->>API: POST /tx {data, nonce}
    API->>Event: create_tx()
    Event->>Security: validate_nonce()
    Security->>RocksDB: is_processed(tx_id)?
    RocksDB-->>Security: false
    Security->>Security: nonce validation
    Security->>Security: timestamp check
    Security-->>Security: valid
    Event-->>API: 201 Accepted + tx_id
    API-->>Client: 201 Created

    API->>Event: handle_tx_proposal()
    Event->>Security: TxProposal
    Security->>P2P: publish(SignedVote)
    P2P->>P2P: Broadcast Gossipsub msg
```

---

## Diagrama de Secuencia UML: Filtrado XDP

```mermaid
sequenceDiagram
    participant Net as Network Packet
    participant XDP as XDP Program
    participant Black as NODES_BLACKLIST
    participant White as NODES_WHITELIST
    participant Host as Host Stack

    Net->>XDP: parse Ethernet header
    XDP->>XDP: parse IPv4 header
    XDP->>XDP: src_ip lookup in BLACKLIST (LPM Trie)
    alt Found in blacklist
        XDP-->>Net: XDP_DROP → discard
    else Not found
        XDP->>White: src_ip lookup in WHITELIST (LPM Trie)
        alt Found in whitelist
            White-->>XDP: continue → XDP_PASS
            XDP->>Host: XDP_PASS → process
        else Not found
            XDP-->>Net: XDP_DROP → discard
        end
    end
```

---

## Diagrama de Secuencia UML: Consenso PoS

```mermaid
sequenceDiagram
    participant V1 as Validator 1
    participant V2 as Validator 2
    participant V3 as Validator 3
    participant DB as RocksDB

    V2->>V1: TxProposal (Gossipsub)
    V1->>V1: validate_nonce()
    V1->>V1: validate_ts()
    V1->>V1: is_processed()
    V1->>V1: Create Vote + Sign(Ed25519)
    V1->>V3: Publish SignedVote
    V3->>V3: Verify Ed25519
    V3->>DB: store vote
    V3->>V2: Publish vote
    V2->>V2: Verify Ed25519
    V2->>DB: store vote

    V1->>V1: Recibe votes → count quorum
    V2->>V2: Recibe votes → count quorum

    alt 2/3 quorum reached
        V1->>V1: create_block()
        V2->>V2: create_block()
        V1->>DB: Store block + Update height
        V2->>DB: Store block + Update height
        V3->>DB: Store block + Update height
        V1->>V2: Broadcast block
        Note over V1,V3: Checkpoint cada 100 blocks
    end
```

---

## Diagrama de Estados UML: NodeState

```mermaid
stateDiagram-v2
    [*] --> INITIALIZING

    INITIALIZING --> RUNNING
    INITIALIZING: load identity keypair
    INITIALIZING: init DB + backups
    INITIALIZING: load eBPF programs
    INITIALIZING: init P2P swarm
    INITIALIZING: init genesis block
    INITIALIZING: init security modules
    INITIALIZING: bootstrap Kademlia

    state RUNNING {
        direction TB
        API_SERVER: REST + WS + RPC + Health
        P2P_EVENT: Gossip + Kad DHT + Sync + Consensus
        METRICS_SERVER: Prometheus :9090 + 50+ metrics

        API_SERVER --> P2P_EVENT
        P2P_EVENT --> METRICS_SERVER
    }

    state ConcurrentTasks {
        direction LR
        TxProposal: Tx proposal handling
        VoteValidation: Vote + Ed25519 verification
        BlockCreation: Block creation + persistence
        Protection: Replay/Sybil/Eclipse
        HotReload: eBPF hot reload
        Backups: Backup scheduling
    }

    RUNNING --> SHUTDOWN
    SHUTDOWN --> [*]

    SHUTDOWN: stop event loop
    SHUTDOWN: close DB
    SHUTDOWN: detach eBPF programs
```

---

## Diagrama de Secuencia UML: Hot Reload

```mermaid
sequenceDiagram
    participant Watch as File Watcher
    participant HRM as HotReload Manager
    participant Cargo as Cargo Build
    participant Loader as eBPF Loader

    Watch->>HRM: file changed
    HRM->>Cargo: detach_all()
    Cargo->>Loader: cargo build → ELF binary
    Loader-->>HRM: ELF binary
    HRM->>Loader: load_new_binary()
    HRM->>Loader: attach_all()
    HRM->>HRM: HOT_RELOAD_SUCCESS.inc()
```

---

## Principios de Diseño

### Defense in Depth (5 Capas)

```mermaid
graph TD
    A5["CAPA 5: APPLICATION (Consensus)<br/>· Slashing por double-vote<br/>· Quorum 2/3 requerido<br/>· Validación firmas Ed25519"] --> A4
    A4["CAPA 4: NETWORK (P2P)<br/>· Anti-eclipse (diversidad IPs)<br/>· mDNS local discovery<br/>· Rate limiting por peer"] --> A3
    A3["CAPA 3: HOST (Security Modules)<br/>· Replay Protection (nonce incremental)<br/>· Sybil Protection (máx 3 conn/IP)<br/>· Peer Store (direcciones persistentes)"] --> A2
    A2["CAPA 2: KERNEL (eBPF/XDP)<br/>· Blacklist LPM Trie (descarte driver)<br/>· Whitelist LPM Trie (peers autorizados)"] --> A1
    A1["CAPA 1: HARDWARE (LXC)<br/>· Aislamiento containers<br/>· Network namespace dedicado"]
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

```mermaid
flowchart LR
    A["Transacción"] --> B["API POST /tx"]
    B --> C["Replay Protection<br/>nonce + timestamp + dedup"]
    C --> D["Validado OK"]
    D --> E["Sign Vote + Ed25519"]
    E --> F["Gossipsub Broadcast"]
    F --> G["Node A recibe"]
    F --> H["Node B recibe"]
    F --> I["Node C recibe"]
    G --> J["Verify Ed25519"]
    H --> K["Verify Ed2v219"]
    I --> L["Verify Ed25519"]
    J --> M["Count vote"]
    K --> N["Count vote"]
    L --> O["Count vote"]
    M --> P["Quorum 2/3 alcanzado?"]
    N --> P
    O --> P
    P -->|"YES"| Q["create_block(transactions)"]
    Q --> R["SHA-256 hash + persist DB"]
    R --> S["Proposer rotation: height % N"]
    S --> T["Checkpoint cada 100 blocks?"]
    T -->|"YES"| U["save checkpoint"]
    T -->|"NO"| V["Notify WebSocket clients"]
    V --> W["Update Prometheus metrics"]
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
