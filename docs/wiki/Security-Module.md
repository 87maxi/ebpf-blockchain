# Security Module

Módulos de seguridad del nodo eBPF: Replay Protection, Sybil Protection, Eclipse Attack Detection y Peer Store. Implementación completa con pruebas unitarias.

---

## Arquitectura de Seguridad

```mermaid
graph TB
    subgraph Defense["DEFENSE IN DEPTH"]
        direction TB

        subgraph L5["CAPA 5: APPLICATION (Consensus)"]
            L5A["Slashing por double-vote"]
            L5B["Quorum 2/3 requerido"]
            L5C["Validación de firmas Ed25519"]
            L5D["Consensus timeout (30s)"]
        end

        subgraph L4["CAPA 4: NETWORK (P2P)"]
            L4A["Anti-eclipse (diversidad de IPs)"]
            L4B["Rate limiting por peer"]
            L4C["mDNS local discovery"]
        end

        subgraph L3["CAPA 3: HOST (Security Modules)"]
            L3A["Replay Protection<br/>(nonce incremental, timestamp)"]
            L3B["Sybil Protection<br/>(máx 3 conexiones/IP, whitelist)"]
            L3C["Peer Store<br/>(direcciones persistentes)"]
        end

        subgraph L2["CAPA 2: KERNEL (eBPF/XDP)"]
            L2A["Blacklist LPM Trie<br/>(descarte a nivel driver)"]
            L2B["Whitelist LPM Trie<br/>(solo peers autorizados)"]
        end

        subgraph L1["CAPA 1: HARDWARE (LXC)"]
            L1A["Aislamiento de containers"]
            L1B["Network namespace dedicado"]
        end
    end

    L5 --> L4 --> L3 --> L2 --> L1
```

---

## 1. Replay Protection

**Archivo**: `ebpf-node/ebpf-node/src/security/replay.rs`
**Estado**: ✅ Implementado
**Almacenamiento**: RocksDB

### Propósito

Prevenir que transacciones o votos sean reutilizados (replay attack) validando que los nonces sean estrictamente incrementales por cada remitente.

### Mecanismo

```mermaid
flowchart TD
    Start["Transacción llega con nonce N"] --> TS["1. Validar timestamp (300s max)<br/>tx.is_timestamp_valid()<br/>NOW - timestamp <= 300s"]

    TS -->|NO| Expired["RECHAZADO (expired)"]
    TS -->|SÍ| Check

    subgraph Check["2. Verificar si tx ya procesada"]
        C1["replay_protection.is_processed"]
    end

    Check -->|SÍ| Duplicate["RECHAZADO (duplicate_tx)"]
    Check -->|NO| Nonce

    subgraph Nonce["3. Validar nonce incremental"]
        N1["replay_protection.validate_nonce(sender, N)"]
        N2["last_nonce >= N → RECHAZADO"]
        N3["last_nonce == N-1 → ACEPTADO"]
    end

    Nonce -->|RECHAZADO| Replay["RECHAZADO (replay)"]
    Nonce -->|ACEPTADO| Register

    subgraph Register["4. Registrar en DB"]
        R1["update_nonce(sender, N+1)"]
        R2["mark_processed(tx_id, ts)"]
    end

    style Expired fill:#f44336,color:#fff
    style Duplicate fill:#f44336,color:#fff
    style Replay fill:#f44336,color:#fff
    style Register fill:#4caf50,color:#fff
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

```mermaid
flowchart TD
    Start["Nuevo peer intenta conectar<br/>IP = 192.168.2.230"] --> WhitelistCheck{"¿Está en whitelist?"}

    WhitelistCheck -->|SÍ| Accepted["ACEPTADO (skip limit)"]
    WhitelistCheck -->|NO| Count

    subgraph Count["Contar conexiones para esta IP"]
        C1["ip_conn:{IP}:{peerX}"]
    end

    Count --> Limit{"count < MAX (3)?"}
    Limit -->|YES| Accepted
    Limit -->|NO| Blocked["RECHAZADO"]

    style Accepted fill:#4caf50,color:#fff
    style Blocked fill:#f44336,color:#fff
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

```mermaid
flowchart TD
    Start["register_peer(peer_id, ip_address)"] --> Calc["Calcular riesgo"]

    subgraph CalcRisk["risk_score Calculation"]
        direction TB
        CR1["peers = total connected peers"]
        CR2["prefixes = unique /24 prefixes"]
        CR3["risk_score = 0"]
        CR4["if peers < 5: risk_score += 20"]
        CR5["if prefixes == 1: risk_score += 40"]
        CR6["if peers < 3: risk_score += 30"]
    end

    CalcRisk --> Threshold{"risk_score > 70?"}
    Threshold -->|SÍ| Remediate
    Threshold -->|NO| Levels

    subgraph Remediate["HIGH Risk Remediation"]
        RM1["disconnect suspicious peers"]
        RM2["request new peers via Kademlia"]
        RM3["log security alert"]
    end

    subgraph Levels["Risk Thresholds"]
        L1["0-30: LOW risk"]
        L2["30-70: MEDIUM risk"]
        L3["70-100: HIGH risk"]
    end

    style Remediate fill:#f44336,color:#fff
    style L1 fill:#4caf50,color:#fff
    style L2 fill:#ffc107,color:#000
    style L3 fill:#f44336,color:#fff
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

```mermaid
flowchart LR
    subgraph L1["CAPA 2: KERNEL (eBPF/XDP)"]
        XDP["XDP Filter<br/>NODES_BLACKLIST / NODES_WHITELIST<br/>DROP si no autorizado"]
    end

    subgraph L3["CAPA 3: HOST (Security Modules)"]
        P2P["P2P Connection Handshake<br/>Sybil Protection<br/>MAX 3 connections per IP"]
        Eclipse["Eclipse Check (every 30s)<br/>Eclipse Detection<br/>Risk scoring + remediation"]
        PeerStore["Peer Store Update<br/>Persistent address book<br/>Save/Load peer metadata"]
        Replay["Message Received (Gossipsub)<br/>Replay Protection<br/>Nonce validation"]
    end

    subgraph L5["CAPA 5: APPLICATION (Consensus)"]
        Consensus["Consensus Logic Execute<br/>Slashing<br/>Double-vote detection"]
    end

    XDP -->|PASS| P2P -->|Connected| Eclipse --> PeerStore --> Replay -->|Valid| Consensus

    style XDP fill:#2196f3,color:#fff
    style Consensus fill:#f44336,color:#fff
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
