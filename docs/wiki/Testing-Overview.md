# Testing Overview

Suite de tests unitarios y de integración para el sistema eBPF Blockchain. Tests de seguridad, consenso, criptografía y arquitectura.

---

## Suite de Tests Unitarios

**Ubicación**: `ebpf-node/ebpf-node/src/tests/mod.rs`
**Total**: 482 líneas, 17 tests distribuidos en 6 módulos

---

### 1. Replay Protection (6 tests)

**Archivo**: `security/replay.rs`

| Test | Descripción | Assert |
|---|---|---|
| `test_first_nonce_accepted` | Primer nonce (1) siempre aceptado | `result.is_ok()` y `result.unwrap() == 2` |
| `test_incremental_nonce_accepted` | Nonce incremental (N+1) aceptado | `is_ok()` y next nonce correcto |
| `test_duplicate_nonce_rejected` | Nonce duplicado rechazado | `result.is_err()` |
| `test_decreasing_nonce_rejected` | Nonce decreciente rechazado | `result.is_err()` |
| `test_transaction_deduplication` | TX duplicada detectada | `is_processed()` después de `mark_processed()` |
| `test_timestamp_validation` | Timestamp válido vs inválido | `is_timestamp_valid()` para current vs epoch |

```rust
#[test]
fn test_first_nonce_accepted() {
    let db = create_test_db();
    let protection = ReplayProtection::new(db);
    let result = protection.validate_nonce("sender1", 1);
    assert!(result.is_ok());
    assert_eq!(result.unwrap(), 2);
}

#[test]
fn test_duplicate_nonce_rejected() {
    let db = create_test_db();
    let protection = ReplayProtection::new(db);
    protection.update_nonce("sender1", 5).unwrap();
    let result = protection.validate_nonce("sender1", 5);
    assert!(result.is_err());
}
```

---

### 2. Sybil Protection (4 tests)

**Archivo**: `security/sybil.rs`

| Test | Descripción | Assert |
|---|---|---|
| `test_ip_limit_enforcement` | Máx 3 conexiones por IP | 4th connection fails |
| `test_connection_counting` | Conteo correcto de conexiones | `count_connections_per_ip()` |
| `test_connection_unregistration` | Desconexión reduce contador | `count == 0` after unregister |
| `test_whitelist_operations` | Whitelist add/remove/list | `get_whitelisted_peer_count()` |

```rust
#[test]
fn test_ip_limit_enforcement() {
    let db = create_test_db();
    let protection = SybilProtection::new(db, 3); // Max 3 per IP
    let ip = Ipv4Addr::new(192, 168, 1, 100);
    
    // First 3 connections should be allowed
    assert!(protection.register_connection(peer1, &ip).is_ok());
    assert!(protection.register_connection(peer2, &ip).is_ok());
    assert!(protection.register_connection(peer3, &ip).is_ok());
    
    // 4th should fail
    assert!(protection.check_ip_limit(peer4, &ip).is_err());
}
```

---

### 3. Eclipse Protection (4 tests)

**Archivo**: `security/eclipse.rs`

| Test | Descripción | Assert |
|---|---|---|
| `test_no_eclipse_risk_diverse` | Pocos riesgo con peers diversos | `score < 30.0` |
| `test_high_eclipse_risk_single_prefix` | Alto riesgo con mismo /24 | `score > 30.0` |
| `test_eclipse_risk_few_peers` | Alto riesgo con 1 peer | `score > 30.0` |
| `test_peer_unregistration` | Desregistro reduce score | `score == 0` after unregister |

```rust
#[test]
fn test_no_eclipse_risk_with_diverse_peers() {
    let db = create_test_db();
    let protection = EclipseProtection::new(db);
    
    protection.register_peer(peer1, "192.168.1.10").unwrap();
    protection.register_peer(peer2, "10.0.0.5").unwrap();
    protection.register_peer(peer3, "172.16.5.20").unwrap();
    
    let (score, prefixes, peers) = protection.calculate_risk_score();
    assert_eq!(peers, 3);
    assert_eq!(prefixes, 3);
    assert!(score < 30.0);
}
```

---

### 4. Block Hash Verification (3 tests)

**Archivo**: `config/node.rs`

| Test | Descripción | Assert |
|---|---|---|
| `test_block_hash_consistency` | Hash determinista | `hash1 == hash2` |
| `test_block_hash_uniqueness` | Diferentes bloques = hashes diferentes | `hash1 != hash2` |
| `test_genesis_block_structure` | Genesis block correcto | `height == 0`, `parent_hash == "0x0"` |

```rust
#[test]
fn test_block_hash_consistency() {
    let block = Block { height: 1, hash: String::new(), ... };
    let hash1 = block.compute_hash();
    let hash2 = block.compute_hash();
    assert_eq!(hash1, hash2, "Hash should be deterministic");
}
```

---

### 5. Ed25519 Signature Verification (3 tests)

**Archivo**: `config/node.rs`

| Test | Descripción | Assert |
|---|---|---|
| `test_vote_signature_verification` | Firma válida se verifica | `result.is_ok()` |
| `test_tampered_vote_rejected` | Vote manipulada rechazada | `result.is_err()` |
| `test_vote_byte_consistency` | Bytes consistentes | `bytes1 == bytes2` |

```rust
#[test]
fn test_vote_signature_verification() {
    let seed = [42u8; 32];
    let signing_key = SigningKey::from_bytes(&seed);
    let verifying_key = VerifyingKey::from(&signing_key);
    
    let vote = Vote::new("tx-123".to_string(), "voter-abc".to_string(), "validator-xyz".to_string());
    let signature = signing_key.sign(vote.to_bytes().as_slice());
    
    let result = verifying_key.verify_strict(&vote.to_bytes(), &signature);
    assert!(result.is_ok(), "Valid signature should verify");
}
```

---

### 6. Consensus Quorum Tests (2 tests)

**Archivo**: `config/node.rs`

| Test | Descripción | Assert |
|---|---|---|
| `test_quorum_calculation` | Quorum (2*total+2)/3 correcto | Múltiples casos de prueba |
| `test_checkpoint_interval` | Checkpoint cada 100 blocks | `CHECKPOINT_INTERVAL == 100` |

```rust
#[test]
fn test_quorum_calculation() {
    let test_cases = vec![
        (1, 1), (2, 2), (3, 2), (4, 3), (5, 4), (10, 7),
    ];
    for (total, expected) in test_cases {
        let quorum = (total * 2 + 2) / 3;
        assert_eq!(quorum, expected);
    }
}
```

---

## Tests de Integración

**Ubicación**: `tests/` (eliminada — los tests principales están integrados en `src/tests/`)

### Integration Test (network_test.rs)

```rust
// tests/integration/network_test.rs
// Verifica:
// - P2P connectivity entre nodos
// - Gossipsub message propagation
// - Block creation y validation
// - Consensus quorum reaching
```

### Backup Test (backup_test.sh)

```bash
# tests/backup_test.sh
# Verifica:
// - Backup creation exitoso
// - Backup restoration correcto
// - Latest symlink actualizado
// - Cleanup de backups antiguos
```

---

## Cobertura de Tests

| Módulo | Tests | Cobertura |
|---|---|---|
| **Replay Protection** | 6 | ✅ Completa (nonce, timestamp, dedup) |
| **Sybil Protection** | 4 | ✅ Completa (limit, counting, whitelist) |
| **Eclipse Protection** | 4 | ✅ Completa (diversity, scoring, unregister) |
| **Block Hash** | 3 | ✅ Completa (consistency, uniqueness, genesis) |
| **Ed25519 Signatures** | 3 | ✅ Completa (verify, tamper, bytes) |
| **Consensus Quorum** | 2 | ✅ Completa (calculation, checkpoints) |
| **eBPF Programs** | — | ⚠️ No hay tests unitarios (requiere kernel) |
| **P2P Networking** | — | ⚠️ No hay tests unitarios (requiere network) |
| **API REST** | — | ⚠️ No hay tests de endpoints |
| **Storage** | — | ⚠️ No hay tests unitarios |

**Total tests unitarios**: 22
**Líneas de código de test**: 482

---

## Ejecución de Tests

```bash
# Todos los tests
cd ebpf-node && cargo test --workspace

# Solo tests de seguridad
cd ebpf-node && cargo test security

# Solo tests de replay protection
cd ebpf-node && cargo test replay_protection_tests

# Con output verbose
cd ebpf-node && cargo test --workspace -- --nocapture

# Solo tests de integración
cargo test --test '*'
```

---

## Referencias

- [tests/mod.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/tests/mod.rs)
- [replay.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/replay.rs)
- [sybil.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/sybil.rs)
- [eclipse.rs](https://github.com/87maxi/ebpf-blockchain/blob/main/ebpf-node/ebpf-node/src/security/eclipse.rs)
- [CI Pipeline](./CI-CD-Pipeline.md)
