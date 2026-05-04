# API Gateway Module

API REST y WebSocket del nodo eBPF: 13 endpoints REST + WebSocket + JSON-RPC + eBPF management, implementados con Axum 0.7.

---

## Arquitectura de la API

```
┌──────────────────────────────────────────────────────────────────┐
│                     API GATEWAY (Axum 0.7)                       │
│                                                                  │
│  Server 1: REST + WS + RPC (puerto 9091/9092)                   │
│  Server 2: Prometheus Metrics (puerto 9090)                      │
│                                                                  │
│  ┌──────────────────────────────────────────────────────────┐   │
│  │              Router (router.rs)                           │   │
│  │                                                          │   │
│  │  Tower Middleware Stack:                                 │   │
│  │  ├── Logging (tracing_subscriber JSON)                   │   │
│  │  ├── Error handling (anyhow)                             │   │
│  │  └── Serialization (serde/serde_json)                    │   │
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
│  │              Shared State                                │   │
│  │                                                          │   │
│  │  Arc<NodeState> = {                                     │   │
│  │    db: Arc<DB>,                                          │   │
│  │    peer_store, replay_protection, sybil_protection,      │   │
│  │    eclipse_protection, tx_rpc, tx_ws,                   │   │
│  │    proposer_rotation_index, validator_peers,             │   │
│  │    signing_key, verifying_key                            │   │
│  │  }                                                       │   │
│  └──────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────┘
```

---

## Endpoints REST API

### Health Check

**`GET /health`**

```json
{
  "status": "healthy",
  "uptime_seconds": 86400,
  "version": "0.2.0",
  "checks": {
    "service": "healthy",
    "database": "connected",
    "network": "connected",
    "consensus": "connected"
  }
}
```

### Node Information

**`GET /api/v1/node/info`**

```json
{
  "node_id": "16Uiu2HAm...",
  "version": "0.2.0",
  "uptime_seconds": 86400,
  "peers_connected": 6,
  "blocks_proposed": 1523,
  "transactions_processed": 45230,
  "current_height": 1523,
  "is_validator": true,
  "stake": 0,
  "reputation_score": 0.0
}
```

### Network Peers

**`GET /api/v1/network/peers`**

```json
{
  "peers": [
    {
      "peer_id": "16Uiu2HAm...",
      "address": "/ip4/192.168.2.211/tcp/50000/p2p/...",
      "transport": "tcp",
      "latency_ms": 2.5,
      "reputation": 0.0,
      "is_validator": true,
      "connected_since": "...",
      "messages_sent": 0,
      "messages_received": 0
    }
  ],
  "total": 6
}
```

### Network Config

**`GET /api/v1/network/config`**

```json
{
  "p2p_port": 50000,
  "max_connections": 0,
  "bootstrap_peers": ["/ip4/.../p2p/..."],
  "mdns_enabled": true,
  "gossipsub_params": {
    "mesh_size": 4,
    "random_mesh_size": 0
  }
}
```

### Create Transaction

**`POST /api/v1/transactions`**

Request Body:
```json
{
  "data": "payload_data",
  "nonce": 42
}
```

Response (201):
```json
{
  "hash": "tx-id-hash",
  "status": "accepted",
  "block_number": null,
  "timestamp": "2026-...",
  "nonce": 42
}
```

Response (400 - invalid nonce):
```json
{
  "hash": "",
  "status": "invalid_nonce",
  "block_number": null,
  "timestamp": "2026-...",
  "nonce": 0
}
```

### Get Transaction

**`GET /api/v1/transactions/:id`**

```json
{
  "id": "tx-hash",
  "hash": "tx-hash",
  "data": "payload_data",
  "nonce": 42,
  "status": "confirmed",
  "block_number": 1520,
  "confirmations": 3,
  "timestamp": 1705312200
}
```

### Latest Block

**`GET /api/v1/blocks/latest`**

```json
{
  "height": 1523,
  "hash": "0xabc123...",
  "parent_hash": "0xdef456...",
  "proposer": "16Uiu2HAm...",
  "timestamp": 1705312200,
  "transactions": ["tx1", "tx2", ...],
  "quorum_votes": 2,
  "total_validators": 3
}
```

### Block by Height

**`GET /api/v1/blocks/:height`**

```json
{
  "height": 1520,
  "hash": "0xabc...",
  "parent_hash": "0xdef...",
  "proposer": "...",
  "timestamp": 1705300000,
  "transactions": [...],
  "quorum_votes": 2,
  "total_validators": 3
}
```

### Security Blacklist

**`GET /api/v1/security/blacklist`**

```json
{
  "entries": [
    {
      "ip": "192.168.2.230",
      "peer_id": null,
      "reason": "sybil_detected",
      "added_at": 1705312200,
      "duration_hours": 0
    }
  ],
  "total": 1
}
```

**`PUT /api/v1/security/blacklist`**

Request:
```json
{ "action": "add", "ip": "192.168.2.230", "reason": "attack" }
```

Response:
```json
{ "success": true, "ip": "192.168.2.230", "action": "added" }
```

### Security Whitelist

**`GET /api/v1/security/whitelist`**

```json
{
  "entries": [
    { "ip": "192.168.2.210", "peer_id": "16Uiu...", "reason": "bootstrap", "added_at": ... }
  ],
  "total": 3
}
```

---

## WebSocket API

**`WS /ws`**

### Server-to-Client Events

| Evento | Payload |
|---|---|
| `block_proposed` | `{ height, hash, proposer, tx_count }` |
| `block_validated` | `{ height, hash, quorum_votes, finality }` |
| `transaction` | `{ id, nonce, timestamp, status }` |
| `peer_connected` | `{ peer_id, address, transport }` |
| `peer_disconnected` | `{ peer_id }` |
| `security_alert` | `{ type, severity, ip, description }` |
| `slashing_event` | `{ validator_id, reason, height, evidence }` |
| `ebpf_hot_reload` | `{ status, message }` |

### Client-to-Server Messages

| Acción | Payload |
|---|---|
| Subscribe | `{ "action": "subscribe", "event": "block_proposed" }` |
| Unsubscribe | `{ "action": "unsubscribe", "event": "block_proposed" }` |
| Subscribe All | `{ "action": "subscribe", "event": "*" }` |
| Ping | `{ "action": "ping" }` |

---

## JSON-RPC API

**`POST /rpc`**

```json
{
  "jsonrpc": "2.0",
  "method": "eth_getBlockByNumber",
  "params": ["latest", false],
  "id": 1
}
```

### Methods Disponibles

| Method | Params | Description |
|---|---|---|
| `eth_getBlockByNumber` | `["latest" \| number, bool]` | Obtener bloque por altura |
| `eth_getTransactionByHash` | `[hash]` | Obtener transacción por hash |
| `eth_getPeerCount` | `[]` | Cantidad de peers |
| `eth_getBalance` | `[address]` | Balance de validador |
| `eth_getValidatorSet` | `[]` | Lista de validadores |
| `eth_getChainHeight` | `[]` | Altura actual |
| `eth_getSlashingEvents` | `[from, to]` | Eventos de slashing |
| `net_peerCount` | `[]` | Peers conectados |
| `net_version` | `[]` | Version de la red |

---

## eBPF Management API

### List Programs

**`GET /api/v1/ebpf/programs`**

```json
{
  "programs": [
    {
      "name": "ebpf_node",
      "type": "xdp",
      "attached": true,
      "ifindex": 2,
      "packets_processed": 152340,
      "packets_dropped": 230
    }
  ]
}
```

### List Maps

**`GET /api/v1/ebpf/maps`**

```json
{
  "maps": [
    { "name": "NODES_WHITELIST", "type": "LPM_TRIE", "entries": 3 },
    { "name": "NODES_BLACKLIST", "type": "LPM_TRIE", "entries": 2 },
    { "name": "LATENCY_STATS", "type": "PERF_EVENT_ARRAY" }
  ]
}
```

---

## Prometheus Metrics

**`GET /metrics`** (text/plain; version=0.0.4)

```
# HELP ebpf_node_xdp_packets_processed_total Total packets processed by XDP
# TYPE ebpf_node_xdp_packets_processed_total gauge
ebpf_node_xdp_packets_processed_total 152340

# HELP ebpf_node_peers_connected Number of connected peers
# TYPE ebpf_node_peers_connected gauge
ebpf_node_peers_connected{status="connected"} 6

# HELP ebpf_node_blocks_proposed_total Total blocks proposed
# TYPE ebpf_node_blocks_proposed_total counter
ebpf_node_blocks_proposed_total 1523
```

---

## Router Assembly

```rust
pub fn create_router(
    state: Arc<NodeState>,
    tx_rpc: mpsc::Sender<Transaction>,
    tx_ws: broadcast::Sender<String>,
) -> Router {
    Router::new()
        .route("/health", get(health::get_health))
        .route("/metrics", get(metrics::get_metrics))
        .route("/api/v1/node/info", get(node::get_node_info))
        .route("/api/v1/network/peers", get(network::get_peers))
        .route("/api/v1/network/config", get(network::get_config))
        .route("/api/v1/network/config", put(network::update_config))
        .route("/api/v1/transactions", post(transactions::create_tx))
        .route("/api/v1/transactions/:id", get(transactions::get_tx))
        .route("/api/v1/blocks/latest", get(blocks::get_latest))
        .route("/api/v1/blocks/:height", get(blocks::get_by_height))
        .route("/api/v1/security/blacklist", get(security::get_blacklist))
        .route("/api/v1/security/blacklist", put(security::update_blacklist))
        .route("/api/v1/security/whitelist", get(security::get_whitelist))
        .route("/api/v1/security/whitelist", put(security::update_whitelist))
        .route("/api/v1/ebpf/programs", get(ebpf::list_programs))
        .route("/api/v1/ebpf/maps", get(ebpf::list_maps))
        .route("/rpc", post(rpc::handle_rpc))
        .route("/ws", get(ws::ws_handler))
        .with_state(state)
}
```

---

## Referencias

- [API.md](../API.md)
- [openapi.yml](../openapi.yml)
- [router.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/api/router.rs)
- [ARCHITECTURE.md](../ARCHITECTURE.md)
