# Module Overview

Vista completa de todos los módulos del sistema eBPF Blockchain, su ubicación, responsabilidad, implementación y relaciones.

---

## Estructura del Workspace

```mermaid
graph TD
    Root["ebpf-blockchain/"]

    subgraph EbpfNode["ebpf-node/ (Cargo workspace · 3 crates)"]
        direction TB
        CargoToml["Cargo.toml (workspace root)"]
        Rustfmt["rustfmt.toml"]
        CargoConfig[".cargo/config.toml (sudo runner eBPF)"]

        subgraph EbpfNodeMain["ebpf-node/ (crate principal · user-space · bin)"]
            direction TB
            MainRS["main.rs (455 líneas)<br/>Entry point"]
            Config["config/ (CLI + tipos de datos)"]
            EbpfMod["ebpf/ (gestión programas eBPF)<br/>loader.rs, programs.rs, hot_reload.rs"]
            API["api/ (13 endpoints REST + WS)<br/>health, node, network, tx, blocks, security, metrics, ws, rpc, ebpf"]
            P2P["p2p/ (libp2p P2P)<br/>swarm, behaviour, event_loop.rs (856 líneas), sync"]
            Security["security/ (módulos seguridad)<br/>replay, sybil, eclipse, peer_store"]
            Db["db/ (Storage RocksDB)<br/>rocksdb.rs, backup.rs"]
            Metrics["metrics/ (Prometheus)<br/>prometheus.rs (500 líneas), system.rs"]
            Tests["tests/ (482 líneas)<br/>replay, sybil, eclipse, quorum"]
        end

        subgraph EbpfEpb["ebpf-node-ebpf/ (kernel-space · no_std)"]
            direction TB
            EBPFMain["main.rs, lib.rs"]
            Programs["programs/<br/>xdp.rs, kprobes.rs, ringbuf.rs, maps.rs"]
        end

        subgraph Common["ebpf-node-common/ (tipos compartidos)"]
            Lib["src/lib.rs (no_std)"]
        end
    end

    subgraph Monitoring["monitoring/ (Stack Observabilidad · Docker Compose)"]
        direction TB
        DockerCompose["docker-compose.yml (8 servicios)"]
        Prometheus["prometheus/"]
        Grafana["grafana/"]
        Loki["loki/"]
        Promtail["promtail/"]
        Tempo["tempo/"]
    end

    subgraph Ansible["ansible/ (Infraestructura · Despliegue)"]
        direction TB
        AnsibleCfg["ansible.cfg"]
        Inventory["inventory/ (hosts.yml, group_vars)"]
        Playbooks["playbooks/ (16 playbooks)"]
        Roles["roles/ (6 roles)"]
    end

    subgraph Tools["tools/ (Herramientas)"]
        direction TB
        SimTool["ebpf-simulation/<br/>Simulador tráfico + ataques"]
        BlockGen["block-generator/<br/>Generador transacciones"]
    end

    subgraph Scripts["scripts/ (Operación)"]
        direction TB
        DeployScript["deploy.sh"]
        BackupScript["backup.sh / restore.sh"]
        LiveLogs["live-logs.sh"]
        LXDPorts["configure-lxd-ports.sh"]
    end

    subgraph Docs["docs/ (Documentación)"]
        direction TB
        Arch["ARCHITECTURE.md, API.md, DEPLOYMENT.md"]
        ADR["adr/ (6 Architecture Decision Records)"]
        Wiki["wiki/ (17 páginas wiki)"]
        OpenAPI["openapi.yml"]
    end

    Root --> EbpfNode
    Root --> Monitoring
    Root --> Ansible
    Root --> Tools
    Root --> Scripts
    Root --> Docs
    Root[".github/ (CI/CD)<br/>ci.yml, ci-cd.yml"]
```

---

## Mapa de Módulos e Interdependencias

```
                        ┌─────────────────────┐
                        │    main.rs          │
                        │  (Entry Point)      │
                        │  · Parse CLI args   │
                        │  · Init logging     │
                        │  · Init metrics     │
                        │  · Init DB          │
                        │  · Load eBPF        │
                        │  · Init identity    │
                        │  · Init security    │
                        │  · Init P2P swarm   │
                        │  · Init genesis     │
                        │  · Spawn servers    │
                        │  · Run event loop   │
                        └──────────┬──────────┘
                                   │
           ┌───────────────────────┼───────────────────────┐
           │                       │                       │
   ┌───────▼────────┐   ┌─────────▼─────────┐   ┌─────────▼─────────┐
   │  config/       │   │    ebpf/          │   │     db/           │
   │  ─────────────  │   │  ───────────────  │   │  ────────────────  │
   │  Opt (CLI)     │   │  EbpfHotReloadMgr │   │  RocksDB init     │
   │  NodeConfig    │   │  load_binary()    │   │  schedule_backups │
   │  NodeState     │───│  load()           │   │  get_data_dir()   │
   │  Block         │   │  attach_all()     │   │  backup.rs        │
   │  Transaction   │   │  programs.rs      │   │  rocksdb.rs       │
   │  Vote/SignedV  │   │  maps.rs          │   │                   │
   │  SlashingEvent │   │  metrics.rs       │   │                   │
   │  Checkpoint    │   └───────────────────┘   └───────────────────┘
   │  NetworkMsg    │
   └────────────────┘
           │                       │                       │
           └───────────────────────┼───────────────────────┘
                                   │
           ┌───────────────────────┼───────────────────────┐
           │                       │                       │
   ┌───────▼────────┐   ┌─────────▼─────────┐   ┌─────────▼─────────┐
   │   p2p/         │   │  security/        │   │  metrics/         │
   │  ─────────────  │   │  ───────────────  │   │  ────────────────  │
   │  Swarm         │   │  ReplayProtect    │   │  Prometheus       │
   │  Behaviour     │   │  SybilProtect     │   │  50+ metrics      │
   │  Event Loop    │   │  EclipseProtect   │   │  system.rs        │
   │  Sync Protocol │   │  PeerStore        │   │  prometheus.rs    │
   └────────────────┘   └───────────────────┘   └───────────────────┘
                                   │
           ┌───────────────────────┼───────────────────────┐
           │                       │                       │
   ┌───────▼────────┐   ┌─────────▼─────────┐   ┌─────────▼─────────┐
   │   api/         │   │ consensus logic   │   │  ebpf-node-ebpf   │
   │  ─────────────  │   │  (inline en       │   │  ────────────────  │
   │  Router        │   │   main.rs +       │   │  xdp.rs           │
   │  health.rs     │   │   config/node.rs) │   │  kprobes.rs       │
   │  node.rs       │   │  Block gen        │   │  ringbuf.rs       │
   │  network.rs    │   │  Quorum 2/3       │   │  maps.rs          │
   │  tx.rs         │   │  Ed25519          │   │  (kernel space)   │
   │  blocks.rs     │   │  Slashing         │   │                   │
   │  security.rs   │   │  Checkpoints      │   │                   │
   │  metrics.rs    │   └───────────────────┘   └───────────────────┘
   │  ws.rs         │
   │  rpc.rs        │
   │  ebpf.rs       │
   └────────────────┘
```

---

## Catálogo de Módulos Completos

### ebpf-node/ebpf-node/ (User-space · Rust · Cargo)

| Módulo | Archivos | Líneas | Estado | Responsabilidad |
|---|---|---|---|---|
| **main.rs** | `src/main.rs` | 455 | ✅ | Entry point, orquesta todos los subsistemas |
| **config/cli.rs** | `config/cli.rs` | ~150 | ✅ | CLI args (clap): iface, bootstrap peers, listen addrs |
| **config/node.rs** | `config/node.rs` | 648 | ✅ | NodeState, Block, Transaction, Vote, SignedVote, SlashingEvent, Checkpoint |
| **ebpf/loader.rs** | `ebpf/loader.rs` | ~100 | ✅ | load_binary(), load() — carga eBPF al kernel |
| **ebpf/programs.rs** | `ebpf/programs.rs` | ~80 | ✅ | list/attach/detach/reload programs |
| **ebpf/hot_reload.rs** | `ebpf/hot_reload.rs` | ~150 | ✅ | EbpfHotReloadManager — file watch + rebuild + reattach |
| **api/router.rs** | `api/router.rs` | ~150 | ✅ | Router assembly con todos los endpoints |
| **api/health.rs** | `api/health.rs` | ~80 | ✅ | GET /health — checks service, DB, network, consensus |
| **api/node.rs** | `api/node.rs` | ~60 | ✅ | GET /api/v1/node/info |
| **api/network.rs** | `api/network.rs` | ~100 | ✅ | GET/PUT /api/v1/network/* |
| **api/transactions.rs** | `api/transactions.rs` | ~100 | ✅ | POST/GET /api/v1/transactions |
| **api/blocks.rs** | `api/blocks.rs` | ~60 | ✅ | GET /api/v1/blocks/* |
| **api/security.rs** | `api/security.rs` | ~120 | ✅ | GET/PUT /api/v1/security/blacklist + whitelist |
| **api/metrics.rs** | `api/metrics.rs` | ~40 | ✅ | GET /metrics (Prometheus format) |
| **api/ws.rs** | `api/ws.rs` | ~100 | ✅ | WS /ws — broadcast events |
| **api/rpc.rs** | `api/rpc.rs` | ~80 | ✅ | POST /rpc (JSON-RPC) |
| **api/ebpf.rs** | `api/ebpf.rs` | ~60 | ✅ | GET/PUT /api/v1/ebpf/* |
| **p2p/swarm.rs** | `p2p/swarm.rs` | ~120 | ✅ | QUIC+TCP+TLS+Noise transport |
| **p2p/behaviour.rs** | `p2p/behaviour.rs` | ~100 | ✅ | Gossipsub+Kademlia+mDNS behaviour |
| **p2p/event_loop.rs** | `p2p/event_loop.rs` | 856 | ✅ | Main event loop: gossip, consensus, sync |
| **p2p/sync.rs** | `p2p/sync.rs` | ~80 | ✅ | Request-Response sync protocol |
| **security/replay.rs** | `security/replay.rs` | ~150 | ✅ | Anti-replay: nonce validation + dedup |
| **security/sybil.rs** | `security/sybil.rs` | ~120 | ✅ | Anti-Sybil: max 3 connections/IP |
| **security/eclipse.rs** | `security/eclipse.rs` | ~100 | ✅ | Anti-eclipse: IP diversity scoring |
| **security/peer_store.rs** | `security/peer_store.rs` | ~80 | ✅ | Persistent peer address book |
| **db/rocksdb.rs** | `db/rocksdb.rs` | ~80 | ✅ | RocksDB init + wrapper |
| **db/backup.rs** | `db/backup.rs` | ~80 | ✅ | Scheduled backups + auto-recovery |
| **metrics/prometheus.rs** | `metrics/prometheus.rs` | 500 | ✅ | 50+ Prometheus metrics |
| **metrics/system.rs** | `metrics/system.rs` | ~60 | ✅ | System metrics (CPU, RAM, threads) |
| **tests/mod.rs** | `tests/mod.rs` | 482 | ✅ | Unit tests: replay, sybil, eclipse, blocks, signatures, quorum |

### ebpf-node/ebpf-node-ebpf/ (Kernel-space · no_std)

| Módulo | Archivos | Estado | Responsabilidad |
|---|---|---|---|
| **xdp.rs** | `programs/xdp.rs` | ✅ | XDP filtering: whitelist/blacklist LPM Trie, microsegundos |
| **kprobes.rs** | `programs/kprobes.rs` | ✅ | KProbes: latency on netif_receive_skb → napi_consume_skb |
| **ringbuf.rs** | `programs/ringbuf.rs` | ⚠️ | Ring buffers (comentado temporalmente por verifier issues) |
| **maps.rs** | `programs/maps.rs` | ✅ | Kernel maps: WHITELIST, BLACKLIST, LATENCY_STATS, START_TIMES |

### monitoring/ (Observabilidad · Docker Compose)

| Servicio | Archivos | Puerto | Estado |
|---|---|---|---|
| **Prometheus** | `prometheus/prometheus.yml` + alerts.yml | :9090 | ✅ |
| **Alertmanager** | `prometheus/alertmanager.yml` | :9093 | ✅ |
| **Grafana** | `grafana/provisioning/` | :3000 | ✅ |
| **Loki** | `loki/loki-config.yml` | :3100 | ✅ |
| **Promtail** | `promtail/promtail-config.yml` | :9080 | ✅ |
| **Tempo** | `tempo/tempo-config.yml` | :3200 | ✅ |
| **Node Exporter** | docker-compose.yml | :9100 | ✅ |
| **EBPF Log Forwarder** | `promtail/ebpf-log-forwarder.py` | — | ✅ |

### ansible/ (Despliegue · Automatización)

| Playbook | Archivo | Estado |
|---|---|---|
| deploy_cluster | `playbooks/deploy_cluster.yml` | ✅ |
| deploy | `playbooks/deploy.yml` | ✅ |
| deploy_attacker | `playbooks/deploy_attacker.yml` | ✅ |
| deploy_victim | `playbooks/deploy_victim.yml` | ✅ |
| health_check | `playbooks/health_check.yml` | ✅ |
| validate_network | `playbooks/validate_network.yml` | ✅ |
| validate_lab | `playbooks/validate_lab.yml` | ✅ |
| setup_ebpf_nodes | `playbooks/setup_ebpf_nodes.yml` | ✅ |
| backup | `playbooks/backup.yml` | ✅ |
| rollback | `playbooks/rollback.yml` | ✅ |
| disaster_recovery | `playbooks/disaster_recovery.yml` | ✅ |
| factory_reset | `playbooks/factory_reset.yml` | ✅ |
| fix_network | `playbooks/fix_network.yml` | ✅ |
| rebuild_and_restart | `playbooks/rebuild_and_restart.yml` | ✅ |

---

## Métricas Categorizadas (50+)

| Categoría | Variables | Ejemplos |
|---|---|---|
| **eBPF** | 5 | `ebpf_node_xdp_packets_processed_total`, `ebpf_node_xdp_blacklist_size`, `ebpf_node_errors_total` |
| **Network** | 8 | `ebpf_node_latency_buckets`, `ebpf_node_messages_received_total`, `ebpf_node_peers_connected`, `ebpf_node_bandwidth_sent_bytes_total` |
| **Consensus** | 8 | `ebpf_node_blocks_proposed_total`, `ebpf_node_consensus_rounds_total`, `ebpf_node_slashing_events_total` |
| **Transactions** | 8 | `ebpf_node_transactions_processed_total`, `ebpf_node_tx_replay_rejected_total`, `ebpf_node_transactions_rejected_total` |
| **P2P** | 4 | `ebpf_node_messages_sent_total`, `ebpf_node_messages_sent_by_type_total`, `ebpf_node_swarm_dial_errors_total` |
| **Database** | 3 | `ebpf_node_rocksdb_write_rate_bytes_total`, `ebpf_node_rocksdb_db_size_bytes` |
| **Security** | 5 | `ebpf_node_security_vote_validation_failures`, `ebpf_node_security_blacklist_size` |
| **eBPF Hot Reload** | 2 | `ebpf_node_hot_reload_success_total`, `ebpf_node_hot_reload_failure_total` |
| **API** | 2 | `ebpf_node_api_request_duration`, `ebpf_node_api_requests_total` |
| **KProbes** | 1 | `ebpf_node_kprobe_hit_count_total` |
| **System** | ~5 | `ebpf_node_memory_usage_bytes`, `ebpf_node_uptime_seconds`, `ebpf_node_thread_count` |

---

## Estado de Implementación

| Componente | Avance | Notas |
|---|---|---|
| eBPF XDP Program | ~95% | Completo: whitelist/blacklist LPM Trie |
| eBPF KProbes | ~90% | Completo: netif_receive_skb + napi_consume_skb |
| eBPF Ringbuf | ~40% | Definido pero comentado (verifier issues) |
| eBPF Hot Reload | ~95% | Completo: file watch + rebuild + reattach |
| P2P Transport | ~95% | QUIC+TCP+TLS+Noise completo |
| Gossipsub 1.1 | ~95% | Completo: topics, mesh, heartbeat |
| Kademlia DHT | ~90% | Routing table + bootstrap + discovery |
| P2P Sync | ~85% | Request-Response protocol implementado |
| Event Loop | ~90% | ~856 líneas: gossip, consensus, voting, slashing |
| Consensus PoS | ~30% | Block gen + quorum + proposer rotation + slashing + checkpoints |
| Ed25519 Signatures | ~95% | Real crypto on votes |
| Security Modules | ~80% | Replay + Sybil + Eclipse + Peer Store todos implementados |
| API REST | ~100% | 13 endpoints completos |
| WebSocket | ~100% | Events: block, tx, peer, security |
| JSON-RPC | ~90% | 9 methods available |
| Storage (RocksDB) | ~100% | Init + backup + recovery |
| Monitoring | ~100% | 50+ metrics + 22 alerts + 12 dashboards |
| Testing | ~60% | 482 lines unit tests |
| CI/CD | ~100% | 6 jobs CI + 6 stages CI/CD |
