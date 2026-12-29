# API Gateway Module

API REST y WebSocket del nodo eBPF: 11 módulos de endpoints con Axum, autenticación y eventos en tiempo real.

---

## Arquitectura de la API

```
┌──────────────────────────────────────────────────────────────────┐
│                     API GATEWAY (Axum)                           │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │                  Router (router.rs)                       │   │
│  │                                                          │   │
│  │  Port 8080 / 9091 ──► Tower Middleware Stack             │   │
│  │     │                                                    │   │
│  │     ├── Logging (tracing)                                │   │
│  │     ├── Error handling (anyhow)                          │   │
│  │     ├── CORS                                             │   │
│  │     └── Request/Response serialization (serde)           │   │
│  └──────────────┬───────────────────────────────────────────┘   │
│                 │                                                │
│  ┌──────────────▼───────────────────────────────────────────┐   │
│  │              Endpoint Modules                            │   │
│  │                                                          │   │
│  │  health.rs    node.rs     network.rs     transactions.rs │   │
│  │  blocks.rs    security.rs metrics.rs    ws.rs            │   │
│  │  rpc.rs       ebpf.rs     responses.rs                   │   │
│  └──────────────┬───────────────────────────────────────────┘   │
│                 │                                                │
│  ┌──────────────▼───────────────────────────────────────────┐   │
│  │              Shared State (Arc<RwLock<NodeState>>)        │   │
│  │                                                          │   │
│  │  · RocksDB instance                                      │   │
│  │  · Consensus state (proposer, validators)                │   │
│  │  · Peer information                                      │   │
│  │  · Security modules (replay, sybil, eclipse)             │   │
│  │  · Metrics registry                                      │   │
│  └──────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

---

## Endpoints REST API

### Health Check

```
GET /health

Response:
{
  "status": "healthy",
  "service": {
    "uptime_seconds": 86400,
    "version": "0.2.0"
  },
  "database": {
    "status": "connected",
    "blocks_count": 1523,
    "transactions_count": 45230,
    "size_bytes": 52428800
  },
  "network": {
    "peers_connected": 6,
    "listening_addresses": ["/ip4/192.168.2.210/tcp/50000"],
    "bootstrap_peers": 3
  },
  "consensus": {
    "height": 1523,
    "proposer_index": 0,
    "validator_count": 3,
    "slashing_events": 0
  }
}
```

### Node Information

```
GET /api/v1/node/info

Response:
{
  "node_id": "16Uiu2HAm...",
  "version": "0.2.0",
  "uptime_seconds": 86400,
  "platform": "x86_64-linux",
  "peers": 6,
  "blocks": 1523,
  "transactions": 45230,
  "height": 1523,
  "validator": true,
  "stake": 1000,
  "reputation": 95,
  "ebpf": {
    "xdp_active": true,
    "kprobes_active": true,
    "blacklist_size": 5,
    "whitelist_size": 3
  }
}
```

### Network Peers

```
GET /api/v1/network/peers

Response:
{
  "peers": [
    {
      "peer_id": "16Uiu2HAm...",
      "multiaddr": "/ip4/192.168.2.211/tcp/50000/p2p/...",
      "direction": "outbound",
      "protocols": ["gossipsub/1.0.0", "kad/1.0.0"],
      "latency_ms": 2.5,
      "reputation": 98,
      "connected_since": "2026-01-15T10:30:00Z"
    }
  ],
  "total": 6,
  "listening_addresses": ["/ip4/0.0.0.0/tcp/50000"]
}
```

```
GET /api/v1/network/config

Response:
{
  "gossipsub": {
    "gossip_degree": 6,
    "mesh_degree_low": 4,
    "mesh_degree_high": 8,
    "heartbeat_interval_ms": 1000
  },
  "kademlia": {
    "protocol": "/ebpf-blockchain/kad/1.0.0",
    "replication_interval_ms": 300000
  },
  "transport": {
    "tcp_port": 50000,
    "quic_port": 50001,
    "mdns_enabled": true
  }
}
```

### Transactions

```
POST /api/v1/transactions

Request Body:
{
  "data": "base64_encoded_payload",
  "nonce": 42
}

Response (201):
{
  "id": "a1b2c3d4...",
  "status": "accepted",
  "timestamp": 1705312200
}

Response (400):
{
  "error": "invalid_nonce",
  "message": "nonce 41 < expected 42"
}

GET /api/v1/transactions/{id}

Response:
{
  "id": "a1b2c3d4...",
  "data": "base64_encoded_payload",
  "nonce": 42,
  "timestamp": 1705312200,
  "confirmed": true,
  "block_height": 1520
}
```

### Blocks

```
GET /api/v1/blocks/latest

Response:
{
  "height": 1523,
  "hash": "0xabc123...",
  "parent_hash": "0xdef456...",
  "proposer": "16Uiu2HAm...",
  "timestamp": 1705312200,
  "transactions_count": 15,
  "quorum_votes": 2,
  "total_validators": 3,
  "size_bytes": 2048
}
```

```
GET /api/v1/blocks/{height}

Response (200): Block object (mismo formato que /latest)
Response (404): { "error": "block_not_found", "height": 9999 }
```

### Security

```
GET /api/v1/security/blacklist

Response:
{
  "ips": ["192.168.2.230", "192.168.2.231"],
  "count": 2,
  "last_updated": "2026-01-15T10:00:00Z"
}
```

```
PUT /api/v1/security/blacklist

Request Body:
{
  "action": "add",
  "ip": "192.168.2.230",
  "reason": "sybil_attack_detected"
}

Response (200):
{
  "status": "added",
  "ip": "192.168.2.230",
  "ebpf_updated": true
}
```

### Prometheus Metrics

```
GET /metrics

Response (text/plain; version=0.0.4):
# HELP xdp_packets_processed_total Total packets processed by XDP
# TYPE xdp_packets_processed_total counter
xdp_packets_processed_total 152340
# HELP xdp_packets_dropped_total Total packets dropped by XDP
# TYPE xdp_packets_dropped_total counter
xdp_packets_dropped_total 230
# HELP p2p_peers_connected Current number of connected peers
# TYPE p2p_peers_connected gauge
p2p_peers_connected{protocol="tcp"} 4
p2p_peers_connected{protocol="quic"} 2
# HELP blocks_proposed_total Total blocks proposed
# TYPE blocks_proposed_total counter
blocks_proposed_total 1523
# HELP transactions_processed_total Total transactions processed
# TYPE transactions_processed_total counter
transactions_processed_total 45230
...
```

---

## WebSocket API

### Conexión

```
WS /ws

Protocol: WebSocket (RFC 6455)
```

### Mensajes del Servidor (Push)

| Evento | Topic | Payload |
|---|---|---|
| **block_proposed** | Block | `{ height, hash, proposer, tx_count }` |
| **block_validated** | Block | `{ height, hash, quorum_votes, finality }` |
| **transaction** | Tx | `{ id, nonce, timestamp, status }` |
| **peer_connected** | Peer | `{ peer_id, multiaddr, direction }` |
| **peer_disconnected** | Peer | `{ peer_id, reason }` |
| **security_alert** | Security | `{ type, severity, ip, description }` |
| **slashing_event** | Security | `{ validator_id, reason, height, evidence }` |

### Mensajes del Cliente (Request)

| Acción | Payload | Descripción |
|---|---|---|
| **subscribe** | `{ "action": "subscribe", "event": "block_proposed" }` | Suscribir a evento |
| **unsubscribe** | `{ "action": "unsubscribe", "event": "block_proposed" }` | Cancelar suscripción |
| **subscribe_all** | `{ "action": "subscribe", "event": "*" }` | Suscribir a todos |
| **ping** | `{ "action": "ping" }` | Heartbeat |

### Flujo WebSocket

```
Client                     Server
  │                          │
  │ ── WS Upgrade ─────────► │  /ws
  │                          │
  │ ◄─ 101 Switching ────── │
  │                          │
  │ ── subscribe:block ────► │
  │                          │
  │ ◄─ block_proposed ───── │  Push events
  │ ◄─ transaction ───────── │
  │ ◄─ peer_connected ────── │
  │ ◄─ security_alert ────── │
  │                          │
  │ ── ping ───────────────► │
  │ ◄─ pong ─────────────── │  Heartbeat
```

---

## JSON-RPC API

```
POST /rpc
Content-Type: application/json

Request:
{
  "jsonrpc": "2.0",
  "method": "eth_getBlockByNumber",
  "params": ["latest", false],
  "id": 1
}

Response:
{
  "jsonrpc": "2.0",
  "result": {
    "height": 1523,
    "hash": "0xabc123...",
    "transactions": [...]
  },
  "id": 1
}
```

### Methods Disponibles

| Method | Params | Description |
|---|---|---|
| `eth_getBlockByNumber` | `["latest" \| number, bool]` | Obtener bloque por altura |
| `eth_getTransactionByHash` | `[hash]` | Obtener transacción por hash |
| `eth_getPeerCount` | `[]` | Cantidad de peers conectados |
| `eth_getBalance` | `[address]` | Balance de validador |
| `eth_getValidatorSet` | `[]` | Lista de validadores |
| `eth_getChainHeight` | `[]` | Altura actual de la chain |
| `eth_getSlashingEvents` | `[from_height, to_height]` | Eventos de slashing |
| `net_peerCount` | `[]` | Peers conectados |
| `net_version` | `[]` | Version de la red |

---

## eBPF Management API

```
GET /api/v1/ebpf/programs

Response:
{
  "programs": [
    {
      "name": "ebpf_node",
      "type": "xdp",
      "attached": true,
      "ifindex": 2,
      "loaded_at": "2026-01-15T10:00:00Z",
      "packets_processed": 152340,
      "packets_dropped": 230
    },
    {
      "name": "netif_receive_skb",
      "type": "kprobe",
      "attached": true,
      "hits": 234567
    }
  ]
}
```

```
GET /api/v1/ebpf/maps

Response:
{
  "maps": [
    {
      "name": "NODES_WHITELIST",
      "type": "LPM_TRIE",
      "entries": 3
    },
    {
      "name": "NODES_BLACKLIST",
      "type": "LPM_TRIE",
      "entries": 2
    },
    {
      "name": "LATENCY_STATS",
      "type": "PERF_EVENT_ARRAY",
      "type": "PERF_EVENT_ARRAY"
    }
  ]
}
```

---

## Router Assembly

```rust
// Ubicado en: ebpf-node/src/api/router.rs

pub fn router(state: AppState) -> Router {
    Router::new()
        // Health
        .route("/health", get(health::get_health))
        
        // Node info
        .route("/api/v1/node/info", get(node::get_node_info))
        
        // Network
        .route("/api/v1/network/peers", get(network::get_peers))
        .route("/api/v1/network/config", get(network::get_config))
        .route("/api/v1/network/config", put(network::update_config))
        
        // Transactions
        .route("/api/v1/transactions", post(transactions::create_tx))
        .route("/api/v1/transactions/{id}", get(transactions::get_tx))
        
        // Blocks
        .route("/api/v1/blocks/latest", get(blocks::get_latest))
        .route("/api/v1/blocks/{height}", get(blocks::get_by_height))
        
        // Security
        .route("/api/v1/security/blacklist", get(security::get_blacklist))
        .route("/api/v1/security/blacklist", put(security::update_blacklist))
        .route("/api/v1/security/whitelist", get(security::get_whitelist))
        .route("/api/v1/security/whitelist", put(security::update_whitelist))
        
        // eBPF
        .route("/api/v1/ebpf/programs", get(ebpf::list_programs))
        .route("/api/v1/ebpf/maps", get(ebpf::list_maps))
        
        // Metrics (Prometheus format)
        .route("/metrics", get(metrics::get_metrics))
        
        // JSON-RPC
        .route("/rpc", post(rpc::handle_rpc))
        
        // State
        .with_state(state)
}
```

---

## Referencias

- [API.md](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/API.md)
- [openapi.yml](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/openapi.yml)
- [router.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/api/router.rs)
- [health.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/api/health.rs)
- [ws.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/api/ws.rs)
- [ARCHITECTURE.md](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/ARCHITECTURE.md)
