# Security Module

Módulos de seguridad del nodo eBPF: Replay Protection, Sybil Protection, Eclipse Attack Detection y Peer Store. Implementación completa con pruebas unitarias.

---

## Arquitectura de Seguridad

```
┌──────────────────────────────────────────────────────────────────────┐
│                    DEFENSE IN DEPTH                                   │
│                                                                       │
│  ┌──────────────────────────────────────────────────────────────┐   │
│  │  CAPA 5: APPLICATION (Consensus)                             │   │
│  │  · Slashing por double-vote                                  │   │
│  │  · Quorum 2/3 requerido                                      │   │
│  │  · Validación de firmas Ed2v219                              │   │
│  │  · Consensus timeout (30s)                                   │   │
│  └──────────────────────────┬───────────────────────────────────┘   │
│                             │                                       │
│  ┌──────────────────────────▼───────────────────────────────────┐   │
│  │  CAPA 4: NETWORK (P2P)                                       │   │
│  │  · Anti-eclipse (diversidad de IPs)                          │   │
│  │  · Rate limiting por peer                                    │   │
│  │  · mDNS local discovery                                      │   │
│  └──────────────────────────┬───────────────────────────────────┘   │
│                             │                                       │
│  ┌──────────────────────────▼───────────────────────────────────┐   │
│  │  CAPA 3: HOST (Security Modules)                             │   │
│  │  · Replay Protection (nonce incremental, timestamp)          │   │
│  │  · Sybil Protection (máx 3 conexiones/IP, whitelist)         │   │
│  │  · Peer Store (direcciones persistentes)                     │   │
│  └──────────────────────────┬───────────────────────────────────┘   │
│                             │                                       │
│  ┌──────────────────────────▼───────────────────────────────────┐   │
│  │  CAPA 2: KERNEL (eBPF/XDP)                                   │   │
│  │  · Blacklist LPM Trie (descarte a nivel driver)              │   │
│  │  · Whitelist LPM Trie (solo peers autorizados)               │   │
│  └──────────────────────────┬───────────────────────────────────┘   │
│                             │                                       │
│  ┌──────────────────────────▼───────────────────────────────────┐   │
│  │  CAPA 1: HARDWARE (LXC)                                      │   │
│  │  · Aislamiento de containers                                 │   │
│  │  · Network namespace dedicado                                │   │
│  └──────────────────────────────────────────────────────────────┘   │
└──────────────────────────────────────────────────────────────────────┘
```

---

## 1. Replay Protection

**Archivo**: `ebpf-node/ebpf-node/src/security/replay.rs`
**Estado**: ✅ Implementado
**Almacenamiento**: RocksDB

### Propósito

Prevenir que transacciones o votos sean reutilizados (replay attack) validando que los nonces sean estrictamente incrementales por cada remitente.

### Mecanismo

```
Transacción llega con nonce N
        │
        ▼
┌───────────────────────────────────┐
│ 1. Validar timestamp (300s max)  │
│    tx.is_timestamp_valid()        │
│    NOW - timestamp <= 300s        │
│                                   │
│    NO → RECHAZADO (expired)       │
│    SÍ → continuar                  │
└──────────────┬────────────────────┘
               │
               ▼
┌───────────────────────────────────┐
│ 2. Verificar si tx ya procesada  │
│    replay_protection.is_processed │
│                                   │
│    SÍ → RECHAZADO (duplicate_tx)  │
│    NO → continuar                  │
└──────────────┬────────────────────┘
               │
               ▼
┌───────────────────────────────────┐
│ 3. Validar nonce incremental     │
│    replay_protection.validate_    │
│    nonce(sender, N)               │
│                                   │
│    last_nonce >= N → RECHAZADO    │
│    last_nonce == N-1 → ACEPTADO   │
└──────────────┬────────────────────┘
               │
               ▼
┌───────────────────────────────────┐
│ 4. Registrar en DB:              │
│    · update_nonce(sender, N+1)    │
│    · mark_processed(tx_id, ts)    │
└───────────────────────────────────┘
```

### Código Real (replay.rs)

```rust
pub fn validate_nonce(&self, sender: &str, nonce: u64) -> Result<u64> {
    let key = format!("processed_tx:{}", sender);
    let next_nonce = match self.db.get(key.as_bytes())? {
        Some(bytes) => {
            let last: u64 = bincode::deserialize(&bytes)?;
            if nonce == last + 1 { last + 1 }  // Expected
            else if nonce <= last { return Err(...); } // Replay
            else { return Err(...); }          // Nonce jump
        }
        None => {  // First tx from sender
            if nonce == 1 { 1 }
            else { return Err(...); }
        }
    };
    Ok(next_nonce)
}

pub fn mark_processed(&self, tx_id: &str, timestamp: u64) -> Result<()> {
    let key = format!("processed:{}", tx_id);
    self.db.put(key.as_bytes(), bincode::serialize(&timestamp)?)?;
    Ok(())
}

pub fn is_processed(&self, tx_id: &str) -> bool {
    let key = format!("processed:{}", tx_id);
    self.db.get(key.as_bytes()).map(|r| r.is_some()).unwrap_or(false)
}
```

### Limpieza Automática

```
Cada hora: limpiar transacciones procesadas > 24h
Iterar keys processed:* y eliminar las con timestamp antiguo
```

### Métricas

| Métrica | Tipo | Descripción |
|---|---|---|
| `ebpf_node_tx_replay_rejected_total` | IntCounter | Tx rechazadas por replay |
| `ebpf_node_transactions_rejected_total` | IntCounter | Tx rechazadas total |
| `ebpf_node_transactions_processed_total` | IntCounter | Tx procesadas |

---

## 2. Sybil Protection

**Archivo**: `ebpf-node/ebpf-node/src/security/sybil.rs`
**Estado**: ✅ Implementado
**Almacenamiento**: RocksDB

### Propósito

Limitar el número de conexiones P2P por dirección IP a un máximo configurable (default: 3), previniendo ataques Sybil.

### Mecanismo

```
Nuevo peer intenta conectar (IP = 192.168.2.230)
        │
        ▼
┌───────────────────────────────────┐
│ ¿Está en whitelist?               │
│ whitelist_peer:{peer_id}?         │
│                                   │
│ SÍ → ACEPTADO (skip limit)        │
│ NO → continuar                    │
└──────────────┬────────────────────┘
               │
               ▼
┌───────────────────────────────────┐
│ Contar conexiones para esta IP   │
│ ip_conn:{192.168.2.230}:{peerX}  │
│                                   │
│ count < MAX (3)? ──YES→ ACEPTADO │
│ count >= MAX (3)? ──YES→ RECHAZADO│
└───────────────────────────────────┘
```

### Código Real (sybil.rs)

```rust
pub fn check_ip_limit(&self, peer_id: PeerId, ip: &Ipv4Addr) -> Result<()> {
    let count = self.count_connections_per_ip(ip);
    if count >= self.max_connections_per_ip {
        return Err(SybilError::IpLimitExceeded { ip: *ip, count });
    }
    self.register_connection(peer_id, ip)?;
    Ok(())
}

pub fn register_connection(&self, peer_id: PeerId, ip: &Ipv4Addr) -> Result<()> {
    let key = format!("ip_conn:{}:{}", ip, peer_id);
    self.db.put(key.as_bytes(), &[1])?;
    Ok(())
}

pub fn count_connections_per_ip(&self, ip: &Ipv4Addr) -> u32 {
    let prefix = format!("ip_conn:{}:", ip);
    self.db.iterator(IteratorMode::Start)
        .filter_map(|item| {
            if let Ok((k, _)) = item {
                if let Ok(k_str) = String::from_utf8(k.to_vec()) {
                    if k_str.starts_with(&prefix) { return Some(1); }
                }
            }
            None
        }).count() as u32
}
```

### Whitelist de Peers

```rust
// Peers explícitamente permitidos (skip Sybil check)
Key: whitelist_peer:{peer_id}
Value: [u8; 1] = 1

init_whitelist(peer_ids) → desde bootstrap peers
add_to_whitelist(peer_id) → manual via API
remove_from_whitelist(peer_id) → manual via API
```

### Métricas

| Métrica | Tipo | Descripción |
|---|---|---|
| `ebpf_node_security_sybil_blocked_total` | IntCounter | Conexiones bloqueadas por Sybil |
| `ebpf_node_security_whitelist_size` | IntGauge | Peers en whitelist |
| `ebpf_node_peers_connected` | IntGauge | Conexiones activas |

---

## 3. Eclipse Attack Detection

**Archivo**: `ebpf-node/ebpf-node/src/security/eclipse.rs`
**Estado**: ✅ Implementado
**Almacenamiento**: RocksDB

### Propósito

Detectar y mitigar ataques de eclipsamiento donde un atacante controla TODAS las conexiones de un nodo.

### Métricas de Detección

```rust
pub struct EclipseProtection {
    db: Arc<DB>,
}

// Algoritmo de scoring:
// 1. Contar IPs únicas entre peers conectados
// 2. Calcular ratio de /24 prefixes
// 3. Score: 0-100 (0 = sin riesgo, 100 = riesgo máximo)
```

### Algoritmo de Detección

```
register_peer(peer_id, ip_address)
        │
        ▼
Calcular riesgo:
┌─────────────────────────────────────────────────────────────┐
│ peers = total connected peers                               │
│ prefixes = unique /24 prefixes                              │
│                                                             │
│ risk_score = 0                                              │
│                                                             │
│ if peers < 5: risk_score += 20                              │
│ if prefixes == 1: risk_score += 40                          │
│ if peers < 3: risk_score += 30                              │
│                                                             │
│ if risk_score > 70:                                         │
│   → disconnect suspicious peers                             │
│   → request new peers via Kademlia                          │
│   → log security alert                                      │
│                                                             │
│ Thresholds:                                                 │
│ 0-30  → LOW risk                                           │
│ 30-70 → MEDIUM risk                                        │
│ 70-100 → HIGH risk (trigger remediation)                   │
└─────────────────────────────────────────────────────────────┘
```

### Métricas Eclipse

| Variable | Bajo Riesgo | Alto Riesgo | Impacto |
|---|---|---|---|
| `peer_ip_diversity` | > 10 | < 5 | Pocos IPs únicas |
| `unique_prefixes` | > 5 | = 1 | Todos de mismo /24 |
| `total_peers` | > 5 | < 3 | Pocos peers |

---

## 4. Peer Store

**Archivo**: `ebpf-node/ebpf-node/src/security/peer_store.rs`
**Estado**: ✅ Implementado
**Almacenamiento**: RocksDB

### Propósito

Mantener un libro de direcciones persistente de todos los peers conocidos, permitiendo reconexión automática y bootstrap después de reinicios.

### Esquema de Datos

```
Key Format                    Value Type        Purpose
───────────────────────────────────────────────────────────────
peer_addr:{peer_id}           Multiaddr         Dirección del peer
peer_info:{peer_id}           PeerInfo struct   Metadata del peer
peer_reputation:{peer_id}     i32               Score de reputación
ip_conn:{ip}:{peer_id}        u32               Conexión Sybil counter
whitelist_peer:{peer_id}      u32 (1)           Peer whitelisted
verifying_key:{peer_id}       [u8; 32]          Ed25519 public key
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
| `all_peers()` | Lista todos los peers conocidos |
| `get_whitelisted_peers()` | Lista peers whitelisted |
| `add_to_whitelist(id)` | Agregar a whitelist |
| `remove_from_whitelist(id)` | Remover de whitelist |
| `save_peers()` | Persistir peer store a DB |
| `load_peers()` | Cargar peer store desde DB |

---

## Integración entre Módulos de Seguridad

```
Paquete de red entra (XDP)
       │
       ▼
┌─────────────┐
│ XDP Filter  │ ← NODES_BLACKLIST / NODES_WHITELIST
│ (ebpf)      │   → DROP si no autorizado
└──────┬──────┘
       │ PASS
       ▼
┌──────────────────┐
│ P2P Connection   │ ← Sybil Protection
│ Handshake        │   → MAX 3 connections per IP
└──────┬───────────┘
       │ Connected
       ▼
┌──────────────────┐
│ Eclipse Check    │ ← Eclipse Detection
│ (every 30s)      │   → Risk scoring + remediation
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ Peer Store       │ ← Persistent address book
│ Update           │   → Save/Load peer metadata
└──────┬───────────┘
       │
       ▼
┌──────────────────┐
│ Message Received │ ← Replay Protection
│ (Gossipsub)      │   → Nonce validation
└──────┬───────────┘
       │ Valid
       ▼
┌──────────────────┐
│ Consensus Logic  │ ← Slashing
│ Execute          │   → Double-vote detection
└──────────────────┘
```

---

## API de Seguridad

### Endpoints (api/security.rs)

| Method | Endpoint | Descripción |
|---|---|---|
| `GET` | `/api/v1/security/blacklist` | Listar IPs en blacklist |
| `PUT` | `/api/v1/security/blacklist` | Agregar/remover IP de blacklist |
| `GET` | `/api/v1/security/whitelist` | Listar IPs en whitelist |
| `PUT` | `/api/v1/security/whitelist` | Agregar/remover IP de whitelist |

### Ejemplos de Respuesta

```json
// GET /api/v1/security/blacklist
{
  "entries": [
    { "ip": "192.168.2.230", "reason": "sybil_detected", "added_at": 1705312200 }
  ],
  "total": 1
}

// PUT /api/v1/security/blacklist
{
  "action": "add",
  "ip": "192.168.2.230",
  "reason": "suspected_attack"
}
→ { "success": true, "ip": "192.168.2.230", "action": "added" }
```

---

## Métricas de Seguridad

| Métrica | Tipo | Categoría | Descripción |
|---|---|---|---|
| `ebpf_node_security_threat_score` | Gauge | Overall | Score de amenaza general (0-100) |
| `ebpf_node_security_blacklist_size` | IntGauge | XDP | Tamaño blacklist eBPF |
| `ebpf_node_security_whitelist_size` | IntGauge | XDP | Tamaño whitelist eBPF |
| `ebpf_node_security_sybil_blocked_total` | IntCounter | Sybil | Conexiones bloqueadas |
| `ebpf_node_tx_replay_rejected_total` | IntCounter | Replay | Tx rechazadas por replay |
| `ebpf_node_security_vote_validation_failures` | IntCounter | Consensus | Votos con firma inválida |

---

## Tests Unitarios (tests/mod.rs)

### Replay Protection Tests (6 tests)

| Test | Descripción |
|---|---|
| `test_first_nonce_accepted` | Primer nonce (1) siempre aceptado |
| `test_incremental_nonce_accepted` | Nonce incremental (N+1) aceptado |
| `test_duplicate_nonce_rejected` | Nonce duplicado rechazado |
| `test_decreasing_nonce_rejected` | Nonce decreciente rechazado |
| `test_transaction_deduplication` | TX duplicada detectada |
| `test_timestamp_validation` | Timestamp válido/inválido |

### Sybil Protection Tests (4 tests)

| Test | Descripción |
|---|---|
| `test_ip_limit_enforcement` | Máx 3 conexiones por IP |
| `test_connection_counting` | Conteo correcto de conexiones |
| `test_connection_unregistration` | Desconexión reduce contador |
| `test_whitelist_operations` | Whitelist add/remove/list |

### Eclipse Protection Tests (4 tests)

| Test | Descripción |
|---|---|
| `test_no_eclipse_risk_diverse` | Pocos riesgo con peers diversos |
| `test_high_eclipse_risk_single_prefix` | Alto riesgo con same /24 |
| `test_eclipse_risk_few_peers` | Alto riesgo con 1 peer |
| `test_peer_unregistration` | Desregistro reduce score |

---

## Referencias

- [ADR-003: eBPF for Security](../adr/003-ebpf-for-security.md)
- [replay.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/replay.rs)
- [sybil.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/sybil.rs)
- [eclipse.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/eclipse.rs)
- [peer_store.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/peer_store.rs)
- [security.rs API](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/api/security.rs)
