# Security Module

Módulos de seguridad del nodo eBPF: Replay Protection, Sybil Protection, Eclipse Attack Detection y Peer Store.

---

## Arquitectura de Seguridad

```
┌─────────────────────────────────────────────────────────────────────┐
│                    DEFENSE IN DEPTH                                 │
│                                                                      │
│  ┌─────────────────────────────────────────────────────────────┐   │
│  │  CAPA 5: APPLICATION (Consensus)                            │   │
│  │  · Slashing por double-vote                                 │   │
│  │  · Quorum 2/3 requerido                                     │   │
│  │  · Validación de firmas Ed25519                             │   │
│  └──────────────────────────┬──────────────────────────────────┘   │
│                             │                                      │
│  ┌──────────────────────────▼──────────────────────────────────┐   │
│  │  CAPA 4: NETWORK (P2P)                                      │   │
│  │  · Anti-eclipse (diversidad de IPs)                         │   │
│  │  · Rate limiting por peer                                   │   │
│  │  · mDNS local discovery                                     │   │
│  └──────────────────────────┬──────────────────────────────────┘   │
│                             │                                      │
│  ┌──────────────────────────▼──────────────────────────────────┐   │
│  │  CAPA 3: HOST (Security Modules)                            │   │
│  │  · Replay Protection (nonce incremental)                    │   │
│  │  · Sybil Protection (máx 3 conexiones/IP)                   │   │
│  │  · Peer Store (direcciones persistentes)                    │   │
│  └──────────────────────────┬──────────────────────────────────┘   │
│                             │                                      │
│  ┌──────────────────────────▼──────────────────────────────────┐   │
│  │  CAPA 2: KERNEL (eBPF/XDP)                                  │   │
│  │  · Blacklist LPM Trie (descarte a nivel driver)             │   │
│  │  · Whitelist LPM Trie (solo peers autorizados)              │   │
│  └──────────────────────────┬──────────────────────────────────┘   │
│                             │                                      │
│  ┌──────────────────────────▼──────────────────────────────────┐   │
│  │  CAPA 1: HARDWARE (LXC)                                     │   │
│  │  · Aislamiento de containers                                │   │
│  │  · Network namespace dedicado                               │   │
│  └─────────────────────────────────────────────────────────────┘   │
└─────────────────────────────────────────────────────────────────────┘
```

---

## 1. Replay Protection

**Archivo**: `ebpf-node/src/security/replay.rs`
**Almacenamiento**: RocksDB

### Propósito

Prevenir que transacciones o votos sean reutilizados (replay attack) validando que los nonces sean estrictamente incrementales por cada remitente.

### Mecanismo

```
Transacción llega con nonce N
        │
        ▼
┌──────────────────────────────┐
│ Lookup en RocksDB:          │
│ processed_tx:{sender_key}   │
│ → last_nonce (u64)          │
└──────────────┬───────────────┘
               │
       ┌───────┴───────┐
       ▼               ▼
  last_nonce      last_nonce
     >= N            < N
       │               │
       ▼               ▼
  RECHAZADO       ACEPTADO
  (replay)            │
                      ▼
               last_nonce == N - 1?
                      │
                ┌─────┴─────┐
                │           │
               SÍ          NO
                │           │
                ▼           ▼
             ACEPTADO   RECHAZADO
             (ok)      (nonce jump)
                │
                ▼
          Update RocksDB:
          processed_tx:{sender} → N
```

### Limpieza Automática

```rust
// Cada hora, limpiar transacciones procesadas > 24h
fn cleanup_old_processed_txs(&self) {
    let cutoff = chrono::Utc::now() - Duration::hours(24);
    for (key, value) in self.db.iter_processed_txs() {
        if value.timestamp < cutoff {
            self.db.delete_processed_tx(&key);
        }
    }
}
```

### Métricas

| Métrica | Tipo | Descripción |
|---|---|---|
| `tx_replay_rejected_total` | Counter | Transacciones rechazadas por replay |
| `tx_nonce_jump_rejected_total` | Counter | Transacciones con nonce salt rechazadas |
| `tx_processed_total` | Counter | Transacciones procesadas exitosamente |

---

## 2. Sybil Protection

**Archivo**: `ebpf-node/src/security/sybil.rs`
**Almacenamiento**: RocksDB

### Propósito

Limitar el número de conexiones P2P por dirección IP a un máximo de 3, previniendo que un atacante cree múltiples identidades falsas desde la misma IP.

### Mecanismo

```
Nuevo peer intenta conectar
        │
        ▼
┌──────────────────────────────┐
│ Extraer IP del multiaddr    │
│ Ej: /ip4/192.168.2.230/...  │
└──────────────┬───────────────┘
               │
               ▼
┌──────────────────────────────┐
│ Contar conexiones existentes │
│ para esta IP en RocksDB:    │
│                               │
│ Key: ip_conn:{ip}:{peer_id} │
│ Value: 1                      │
└──────────────┬───────────────┘
               │
       ┌───────┴────────┐
       │                │
   count < 3       count >= 3
       │                │
       ▼                ▼
   ACEPTADO       RECHAZADO
   (conectar)     (deny)
       │
       ▼
  Registrar en RocksDB:
  ip_conn:{192.168.2.230}:{peer_id} = 1
```

### Whitelist de Peers

```rust
// Peers explícitamente permitidos (validadores Bootstrap)
Key: whitelist_peer:{peer_id}
Value: 1

Si un peer está en whitelist:
  · Se salta el conteo de conexiones Sybil
  · Se incluye automáticamente en el mesh de Gossipsub
  · Se persiste en Peer Store
```

### Métricas

| Métrica | Tipo | Descripción |
|---|---|---|
| `security_sybil_blocked_total` | Counter | Conexiones bloqueadas por Sybil |
| `security_whitelist_size` | Gauge | Cantidad de peers en whitelist |
| `security_active_connections` | Gauge | Conexiones activas actuales |

---

## 3. Eclipse Attack Detection

**Archivo**: `ebpf-node/src/security/eclipse.rs`
**Almacenamiento**: RocksDB

### Propósito

Detectar y mitigar ataques de eclipsamiento donde un atacante controla TODAS las conexiones de un nodo, aislándolo del resto de la red legítima.

### Métricas de Detección

```rust
struct EclipseMetrics {
    /// Score de riesgo de eclipse (0-100)
    eclipse_risk_score: f64,
    
    /// Cantidad de IPs únicas entre peers conectados
    peer_ip_diversity: u64,
    
    /// Ratio de peers de subred attacker
    attacker_subnet_ratio: f64,
    
    /// Tiempo promedio de respuesta de peers
    avg_peer_response_time_ms: f64,
}
```

### Algoritmo de Detección

```
Cada 30 segundos se evalúa:

1. peer_ip_diversity < 5
   → Riesgo ALTO (todos los peers de pocas IPs)
   
2. attacker_subnet_ratio > 0.7
   → Riesgo ALTO (mayoría de peers en subred attacker)
   
3. avg_peer_response_time_ms > 5000
   → Riesgo MEDIO (peers lentos, posible interceptación)

4. Si eclipse_risk_score > 70:
   → Desconectar peers sospechosos
   → Solicitar nuevos peers vía Kademlia
   → Registrar SecurityAlert
   → Activar whitelist强制 mode
```

### Variables de Riesgo

| Variable | Umbral Bajo | Umbral Alto | Impacto |
|---|---|---|---|
| `peer_ip_diversity` | < 5 | > 10 | Baja diversidad = riesgo |
| `attacker_subnet_ratio` | < 0.3 | > 0.7 | Alta proporción attacker |
| `avg_response_time_ms` | < 1000 | > 5000 | Latencia anormal |
| `consecutive_sync_failures` | < 3 | > 10 | Fallos consecutivos |

---

## 4. Peer Store

**Archivo**: `ebpf-node/src/security/peer_store.rs`
**Almacenamiento**: RocksDB

### Propósito

Mantener un libro de direcciones persistente de todos los peers conocidos, permitiendo reconexión automática y bootstrap después de reinicios.

### Esquema de Datos

```
Key Format                    Value Type        Purpose
────────────────────────────────────────────────────────────────
peer_addr:{peer_id}           Multiaddr         Dirección del peer
peer_info:{peer_id}           PeerInfo struct   Metadata del peer
peer_reputation:{peer_id}     i32               Score de reputación
ip_conn:{ip}:{peer_id}        u32               Conexión Sybil counter
whitelist_peer:{peer_id}      u32              1 = whitelisted
```

### PeerInfo Structure

```rust
pub struct PeerInfo {
    pub peer_id: String,           // Libp2p peer ID
    pub public_key: String,        // Ed25519 public key
    pub agent_version: String,     // Version del agente
    pub protocols: Vec<String>,    // Protocols soportados
    pub last_seen: u64,            // Unix timestamp
    pub connection_count: u64,     # Veces conectado
    pub first_seen: u64,           // Primera conexión
}
```

### Operaciones

| Operación | Descripción |
|---|---|
| `add_peer(addr, info)` | Registrar nuevo peer |
| `update_reputation(id, delta)` | Actualizar score (+/-) |
| `get_peers()` | Lista todos los peers conocidos |
| `get_whitelist()` | Lista peers whitelisted |
| `add_to_whitelist(id)` | Agregar a whitelist |
| `remove_from_whitelist(id)` | Remover de whitelist |
| `cleanup_stale(max_age_hours)` | Remover peers no vistos en K horas |

---

## Integración entre Módulos de Seguridad

```
┌──────────────────────────────────────────────────────────────────┐
│                     Security Integration Flow                    │
│                                                                  │
│  Paquete de red entra (XDP)                                     │
│       │                                                         │
│       ▼                                                         │
│  ┌─────────────┐                                                │
│  │ XDP Filter  │ ← NODES_BLACKLIST / NODES_WHITELIST           │
│  │ (ebpf)      │   → DROP si no autorizado                     │
│  └──────┬──────┘                                                │
│         │ PASS                                                  │
│         ▼                                                       │
│  ┌──────────────────┐                                          │
│  │ P2P Connection   │ ← Sybil Protection                      │
│  │ Handshake        │   → MAX 3 connections per IP            │
│  └──────┬───────────┘                                          │
│         │ Connected                                             │
│         ▼                                                       │
│  ┌──────────────────┐                                          │
│  │ Eclipse Check    │ ← Eclipse Detection                     │
│  │ (every 30s)      │   → Risk scoring + remediation          │
│  └──────┬───────────┘                                          │
│         │                                                       │
│         ▼                                                       │
│  ┌──────────────────┐                                          │
│  │ Peer Store       │ ← Persistent address book               │
│  │ Update           │   → Save/Load peer metadata             │
│  └──────┬───────────┘                                          │
│         │                                                       │
│         ▼                                                       │
│  ┌──────────────────┐                                          │
│  │ Message Received │ ← Replay Protection                     │
│  │ (Gossipsub)      │   → Nonce validation                    │
│  └──────┬───────────┘                                          │
│         │ Valid                                                 │
│         ▼                                                       │
│  ┌──────────────────┐                                          │
│  │ Consensus Logic  │ ← Slashing                              │
│  │ Execute          │   → Double-vote detection               │
│  └──────────────────┘                                          │
└──────────────────────────────────────────────────────────────────┘
```

---

## API de Seguridad

### Blacklist Management

```bash
# Agregar IP a blacklist
PUT /api/v1/security/blacklist
{
    "action": "add",
    "ip": "192.168.2.230",
    "reason": "suspected_attack"
}

# Remover IP de blacklist
PUT /api/v1/security/blacklist
{
    "action": "remove",
    "ip": "192.168.2.230"
}

# Listar blacklist
GET /api/v1/security/blacklist
→ { "ips": ["192.168.2.230", ...], "count": 1 }

# Clear blacklist
PUT /api/v1/security/blacklist
{
    "action": "clear"
}
```

### Whitelist Management

```bash
# Agregar IP a whitelist
PUT /api/v1/security/whitelist
{
    "action": "add",
    "ip": "192.168.2.210"
}

# Listar whitelist
GET /api/v1/security/whitelist
→ { "ips": ["192.168.2.210", ...], "count": 3 }
```

### Security Status

```bash
# Overall security status
GET /api/v1/security/status
→ {
    "threat_score": 15,
    "blacklist_size": 5,
    "whitelist_size": 3,
    "active_connections": 12,
    "sybil_blocked_today": 3,
    "eclipse_risk": "low",
    "replay_rejected_today": 0
  }
```

---

## Métricas de Seguridad

| Métrica | Tipo | Categoría | Descripción |
|---|---|---|---|
| `security_threat_score` | Gauge | Overall | Score de amenaza general (0-100) |
| `security_blacklist_size` | Gauge | XDP | Tamaño de blacklist eBPF |
| `security_whitelist_size` | Gauge | XDP | Tamaño de whitelist eBPF |
| `security_sybil_blocked_total` | Counter | Sybil | Conexiones bloqueadas por Sybil |
| `security_replay_rejected_total` | Counter | Replay | Transacciones rechazadas por replay |
| `security_vote_validation_failures_total` | Counter | Consensus | Votos con firma inválida |
| `security_double_vote_attempts_total` | Counter | Slashing | Intentos de double-vote |
| `security_eclipse_risk_score` | Gauge | Eclipse | Score de riesgo de eclipse |
| `security_peer_ip_diversity` | Gauge | Eclipse | IPs únicas entre peers |

---

## Referencias

- [ADR-003: eBPF for Security](https://github.com/87maxi/ebpf-blockchain/blob/main/docs/adr/003-ebpf-for-security.md)
- [replay.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/replay.rs)
- [sybil.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/sybil.rs)
- [eclipse.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/eclipse.rs)
- [peer_store.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/peer_store.rs)
- [security.rs API](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/api/security.rs)
- [Issue #3: Security Bug Report](https://github.com/87maxi/ebpf-blockchain/issues/3)
