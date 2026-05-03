# System Architecture

Arquitectura completa del sistema eBPF Blockchain, organizado en 5 capas con defensa en profundidad.

---

## Diagrama de Arquitectura General

```
┌─────────────────────────────────────────────────────────────────────────────┐
│                        CLIENT / EXTERNAL                                   │
│   (Wallet, Explorer, Attacker, Victim, Monitoring)                          │
└──────────────────────────────┬──────────────────────────────────────────────┘
                               │ HTTPS / WS / P2P
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 5: CLIENT                                                             │
│  ┌──────────────┐  ┌──────────────┐  ┌───────────────┐  ┌───────────────┐  │
│  │ Wallet UI    │  │ Blockchain   │  │ Simulation    │  │ Attack/Victim │  │
│  │ (Explorer)   │  │ Explorer     │  │ Tool          │  │ Scripts       │  │
│  └──────────────┘  └──────────────┘  └───────────────┘  └───────────────┘  │
└──────────────────────────────┬──────────────────────────────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 4: API GATEWAY (user-space · Rust · Axum)                            │
│  ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────┐ ┌──────────────────┐ │
│  │ Health   │ │ Node     │ │ Network  │ │ Tx/Block │ │ Security/EBPF    │ │
│  │ /health  │ │ /info    │ │ /peers   │ │ /tx, /bl │ │ /security/*      │ │
│  └──────────┘ └──────────┘ └──────────┘ └──────────┘ └──────────────────┘ │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │ WebSocket (/ws) — Eventos en tiempo real: block, tx, peer, security │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │ Prometheus Metrics (/metrics) — 50+ métricas exportadas              │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────┬──────────────────────────────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 3: CORE / BUSINESS LOGIC (Tokio runtime)                              │
│  ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌────────────┐ ┌─────────┐  │
│  │ Consensus  │ │ P2P Swarm  │ │ Security   │ │ Block Gen  │ │ Sync    │  │
│  │ (PoS)      │ │ (libp2p)   │ │ Modules    │ │ & Quorum   │ │ (Sync)  │  │
│  └────────────┘ └────────────┘ └────────────┘ └────────────┘ └─────────┘  │
│  ┌──────────────────────────────────────────────────────────────────────┐  │
│  │ Hot Reload Manager — Recompila y recarga eBPF sin reiniciar nodo     │  │
│  └──────────────────────────────────────────────────────────────────────┘  │
└──────────────────────────────┬──────────────────────────────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 2: STORAGE (RocksDB embebido)                                          │
│  ┌──────────────────────────────────────────────────────────────────────┐   │
│  │ blocks.db │ transactions.db │ state.db │ peers.db │ backups/         │   │
│  └──────────────────────────────────────────────────────────────────────┘   │
│  LSM-tree · Compresión SNAPPY · Backup automático cada 6h                   │
└──────────────────────────────┬──────────────────────────────────────────────┘
                               │
┌──────────────────────────────▼──────────────────────────────────────────────┐
│  CAPA 1: KERNEL (eBPF)                                                      │
│  ┌─────────────────┐  ┌─────────────────┐  ┌──────────────────────────┐   │
│  │ XDP Program     │  │ KProbes         │  │ Ringbuf                  │   │
│  │ (xdp.rs)        │  │ (kprobes.rs)    │  │ (ringbuf.rs)             │   │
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
└─────────────────────────────────────────────────────────────────────────────┘
```

---

## Capas del Sistema

### Capa 1 — Kernel (eBPF)
- **XDP (eXpress Data Path)**: Filtrado de paquetes a nivel driver de red (microsegundos)
- **KProbes**: Monitorización de latencia en `netif_receive_skb` → `napi_consume_skb`
- **Mapas del kernel**: Whitelist/Blacklist (LPM trie), Latency Stats (histograma), Start Times

### Capa 2 — Storage (RocksDB)
- Base de datos embebida LSM-tree con compresión SNAPPY
- Almacena: bloques, transacciones, estado del nodo, peers, backups
- Recovery automático desde backup más reciente

### Capa 3 — Core / Business Logic (Rust + Tokio)
- **Consenso PoS**: Rotación de proponentes, quorum 2/3, firmas Ed25519
- **P2P**: libp2p swarm con Gossipsub, Kademlia, QUIC/TCP
- **Seguridad**: Replay Protection, Sybil Protection, Eclipse Protection
- **Hot Reload**: Recompilación y recarga de eBPF sin reiniciar

### Capa 4 — API Gateway (Axum)
- REST API en puerto 8080/9091
- WebSocket en `/ws` para eventos en tiempo real
- Prometheus metrics en `/metrics` (50+ métricas)

### Capa 5 — Client / Externo
- Wallets, exploradores, herramientas de simulación, scripts de ataque

---

## Principios de Diseño

### Defense in Depth

```
HARDWARE → KERNEL (XDP) → HOST (Sybil/Replay) → NETWORK (Eclipse) → APPLICATION (Slashing)
```

5 capas de seguridad que se activan secuencialmente:

1. **Hardware/Virtual**: LXC containers con aislamiento
2. **Kernel (eBPF/XDP)**: Filtrado de paquetes en microsegundos
3. **Host (Security Modules)**: Anti-replay, anti-Sybil (máx. 3 conexiones/IP)
4. **Network (P2P)**: Anti-eclipse (diversidad de IPs), mDNS discovery
5. **Application (Consensus)**: Slashing por double-vote, quorum 2/3

### Separación de Servidores

```
Puerto 8080/9091  → REST API + WebSocket
Puerto 9090       → Prometheus Metrics (servidor separado)
Puerto 50000+     → P2P (TCP + QUIC)
Puerto 9092       → WebSocket (puerto dedicado)
```

La separación de pueros evita que la recopilación de métricas de Prometheus interfiera con las solicitudes de la API REST.

---

## Tecnologías Clave

| Tecnología | Propósito | ADR |
|---|---|---|
| [Rust](https://www.rust-lang.org/) | Lenguaje principal (seguridad de memoria) | [ADR-001](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/001-rust-implementation.md) |
| [Aya](https://github.com/aya-rs/aya) | Framework eBPF para Rust | [ADR-003](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/003-ebpf-for-security.md) |
| [libp2p](https://libp2p.io/) | Networking P2P | [ADR-005](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/005-libp2p-networking.md) |
| [RocksDB](https://rocksdb.org/) | Base de datos embebida | [ADR-004](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/004-rocksdb-storage.md) |
| [Tokio](https://tokio.rs/) | Runtime async | [ADR-001](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/001-rust-implementation.md) |
| [Axum](https://github.com/tokio-rs/axum) | HTTP API + WebSocket | [ADR-001](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/001-rust-implementation.md) |
| [ed25519-dalek](https://github.com/dalek-cryptography/ed25519-dalek) | Firmas criptográficas | [ADR-002](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/002-consensus-algorithm.md) |
| [Grafana Stack](https://grafana.com/docs/grafana-cloud/) | Observabilidad | [ADR-006](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/006-observability-stack.md) |

---

## Flujo de Datos: Propuesta de Bloque

```
[Transacción] → [API POST /tx] → [Validación Nonce] → [RocksDB]
                                                    ↓
                                            [Gossipsub Broadcast]
                                                    ↓
                                        [Node recibe propuesta]
                                                    ↓
                                    [Valida firmas Ed25519 + Quorum 2/3]
                                                    ↓
                                        [Agrega a nuevo bloque]
                                                    ↓
                                [Proponente firma bloque + broadcast]
                                                    ↓
                                    [Nodos validan → Agregan a chain]
                                                    ↓
                              [Checkpoint cada 100 bloques → RocksDB]
```

## Flujo de Datos: Filtrado XDP

```
[Paquete Ethernet entra] → [XDP Program se ejecuta]
                                    ↓
                    [Parsea headers Ethernet + IPv4]
                                    ↓
            ┌───────────────────────┴───────────────────────┐
            ↓                                               ↓
[IP en NODES_BLACKLIST?]                           [IP en NODES_WHITELIST?]
            ↓                                               ↓
    SÍ → XDP_DROP (descartado)                    SÍ → Sigue
    NO → Sigue                                        ↓
                            ┌───────────────────────────┘
                            ↓
                    [Envía a stack de red del host]
                            ↓
                    [XDP_PASS — paquete permitido]
```

---

## Referencias

- [Architecture Document (ARCHITECTURE.md)](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ARCHITECTURE.md)
- [Architecture Audit Report](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ARCHITECTURE-AUDIT-REPORT.md)
- [Comprehensive Project Analysis](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/COMPREHENSIVE-PROJECT-ANALYSIS.md)
- [Deep System Analysis](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ANALISIS_PROFUNDO_SISTEMA.md)
