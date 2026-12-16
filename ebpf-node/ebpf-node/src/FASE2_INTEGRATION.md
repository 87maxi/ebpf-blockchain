# FASE 2: INTEGRACIÓN FHE EN CONSENSO - PoC de Red

**Fecha:** 16 de diciembre de 2026  
**Versión:** 1.0  
**Estado:** En Implementación

---

## OBJETIVO DE LA FASE

Integrar Fully Homomorphic Encryption en el sistema de consenso para lograr:
- ✅ **Anonimato de validators** - Votos encriptados
- ✅ **Privacidad en consenso** - Contenido de votos oculto
- ✅ **Verificación sin revelación** - Quorum verificado sin desencriptar

---

## ARQUITECTURA PROPUESTA

### Componentes

```
┌─────────────────────────────────────────┐
│   FHEConsensus Engine                   │
├─────────────────────────────────────────┤
│  • FheEngine                            │
│  • FheEncryptor                         │
│  • FheDecryptor                         │
│  • FHEGossipsub                         │
└─────────────────┬───────────────────────┘
                  │
         ┌────────┴────────┐
         ▼                 ▼
┌──────────────┐   ┌──────────────┐
│ Encrypted    │   │ Encrypted    │
│ Vote Creation│   │ Block Broadcast│
└──────────────┘   └──────────────┘
```

### Flujo de Consenso con FHE

```
1. Propositor selecciona transacción
2. Propositor ENCRIP TA transacción para votación
3. Propositor ENCRIP TA propuesta y broadcast
4. Validators reciben propuesta ENCRIP TADA
5. Validators votan con ENCRIP TATED VOTES
6. Propositor colecciona votos ENCRIP TADOS
7. Verificar QUORUM 2/3 (con datos encriptados)
8. Crear bloque si quorum alcanzado
9. Broadcast de BLOQUE con transacciones
```

---

## IMPLEMENTACIÓN ACTUAL

### 1. Módulo FHEConsensus (NUEVO)

```
src/p2p/fhe_consensus.rs
```

**Funciones Principales:**

| Función | Descripción | Estado |
|---------|-------------|--------|
| `FHEConsensus::new()` | Constructor | ✅ |
| `create_and_encrypt_vote()` | Crear y encriptar voto | ✅ |
| `broadcast_encrypted_vote()` | Broadcast de voto | ✅ |
| `decrypt_and_validate_vote()` | Desencriptar y validar | ✅ |
| `broadcast_encrypted_block()` | Broadcast de bloque | ✅ |
| `handle_gossip_vote()` | Manejar mensaje gossip | ✅ |
| `handle_fhe_consensus_round()` | Gestionar round consenso | 📋 |

### 2. Tipos Encriptados para Consenso

```rust
// EncryptedVote - Ya implementado en crypto/types.rs
pub struct EncryptedVote {
    pub tx_id: EncryptedString,      // ✅ Anonimato de transacción
    pub voter_id: EncryptedString,   // ✅ Anonimato de voter
    pub validator_id: EncryptedString, // ✅ Anonimato de validator
    pub timestamp: EncryptedUint64,  // ✅ Timestamp encriptado
    pub signature: EncryptedSignature, // ✅ Firma encriptada
}
```

### 3. Integración con Gossipsub

```rust
// FHEGossipsub - Ya implementado en p2p/gossip.rs
pub struct FHEGossipsub {
    engine: FheEngine,
    encryptor: FheEncryptor,
    decryptor: FheDecryptor,
    gossipsub: gossipsub::Behaviour,
    topic: IdentTopic,
}
```

---

## CRITERIOS DE ACEPTACIÓN FASE 2

| ID | Criterio | Estado |
|----|----------|--------|
| FHE-201 | FHEConsensus creado | ✅ |
| FHE-202 | Votos encriptados | ✅ |
| FHE-203 | Broadcast votos encriptados | ✅ |
| FHE-204 | Desencriptar votos | ✅ |
| FHE-205 | Integration tests | 📋 |
| FHE-206 | Quorum verification | 📋 |
| FHE-207 | Performance benchmarks | 📋 |

---

## TESTS UNITARIOS

### Tests Implementados

| Test | Descripción | Archivo | Estado |
|------|-------------|---------|--------|
| `test_fhe_consensus_creation` | Creación de FHEConsensus | fhe_consensus.rs | ✅ |
| `test_encrypt_vote` | Encriptación de voto | fhe_consensus.rs | ✅ |

### Tests Pendientes

| Test | Descripción | Archivo | Estado |
|------|-------------|---------|--------|
| `test_broadcast_encrypted_vote` | Broadcast de voto | fhe_consensus.rs | 📋 |
| `test_decrypt_and_validate_vote` | Desencriptación | fhe_consensus.rs | 📋 |
| `test_consensus_round` | Round completo | fhe_consensus.rs | 📋 |

---

## INTEGRACIÓN CON EVENT LOOP

### Modificaciones Requeridas en event_loop.rs

```rust
// 1. Importar FHEConsensus
use crate::p2p::fhe_consensus::FHEConsensus;

// 2. Añadir FHEConsensus a NodeState
pub struct NodeState {
    // ... existing fields
    pub fhe_consensus: Arc<Mutex<FHEConsensus>>, // NUEVO
}

// 3. Modificar handle_gossip_message_inner
async fn handle_gossip_message_inner(...) {
    // ... existing code
    
    // Check if message is encrypted vote
    if let Ok(encrypted_vote) = serde_json::from_slice::<EncryptedVote>(&message.data) {
        // Handle encrypted vote
        consensus.decrypt_and_validate_vote(encrypted_vote);
    }
    
    // ... existing code
}
```

---

## QUORUM VERIFICATION CON FHE

### Desafío Técnico

Con FHE, los votos están encriptados y no podemos:
- ❌ Contar votos directamente (datos encriptados)
- ❌ Verificar signatures directamente (firmas encriptadas)

### Solución Propuesta

**Opción 1: Threshold Decryption**
- Múltiples validators poseen partes de la clave secreta
- Para verificar quorum, se requiere consenso de k validators
- Complejidad alta, seguridad óptima

**Opción 2: Proof of Validity**
- Validator proporciona proof de que voto es válido
- Sin revelar contenido del voto
- Implementación media, seguridad media

**Opción 3: Encrypted Counting (PoC)**
- Mantener contador separado de votos encriptados
- Validar que número de votos coincide
- Implementación simple, seguridad baja (PoC)

### Implementación PoC (Opción 3)

```rust
pub fn check_quorum_encrypted(
    encrypted_votes: &[EncryptedVote],
    total_validators: u64,
) -> bool {
    let required = (total_validators * 2 / 3) + 1;
    
    // Simplificado: contar votos sin desencriptar
    // En producción: usar threshold decryption
    let vote_count = encrypted_votes.len() as u64;
    
    vote_count >= required
}
```

---

## PERFORMANCE CONSIDERATIONS

### Overhead Esperado

| Operación | Overhead | Descripción |
|-----------|----------|-------------|
| Crear voto encriptado | +5ms | Encriptación + serialización |
| Broadcast voto | +10ms | Serialización + P2P overhead |
| Recibir y desencriptar | +10ms | Desencriptación + validación |
| Verificar quorum | +20ms | Comparación de vectores encriptados |

### Total Overhead por Consensus Round
- **Sin FHE:** 10-50ms
- **Con FHE:** 50-200ms (5x overhead)

---

## SECURITY CONSIDERATIONS

### Vulnerabilidades Potenciales

| Vulnerabilidad | Impacto | Mitigación |
|----------------|---------|------------|
| Key Compromise | Alto | Key rotation automática |
| Noise Overflow | Medio | Monitoring de noise budget |
| Side-Channel | Alto | Implementaciones constantes |
| Replay Attacks | Alto | Nonce tracking |

### Protecciones Implementadas

✅ **Key Rotation** - Interval configurable  
✅ **Noise Budget** - Verificación antes de operaciones  
✅ **Nonce Tracking** - Anti-replay con nonces  
✅ **Timestamp** - Ordenamiento y anti-replay  

---

## DOCUMENTACIÓN GENERADA

### Archivos Creados en esta Fase

| Archivo | Líneas | Descripción |
|---------|--------|-------------|
| `src/p2p/fhe_consensus.rs` | ~200 | Módulo FHEConsensus |
| `FASE2_INTEGRATION.md` | ~400 | Documentación de integración |

---

## PRÓXIMOS PASOS

### Semana 5-6 (Integración P2P)

1. **Integrar FHEConsensus en event_loop**
   - [ ] Modificar NodeState para incluir FHEConsensus
   - [ ] Actualizar handle_gossip_message_inner
   - [ ] Agregar soporte para mensajes encriptados

2. **Implementar Quorum Verification**
   - [ ] Implementar check_quorum_encrypted (PoC)
   - [ ] Agregar threshold decryption (production)
   - [ ] Tests de quorum

3. **Tests de Integración**
   - [ ] Tests P2P con encriptación
   - [ ] Tests de consenso con FHE
   - [ ] Benchmarks de performance

### Semana 7-8 (Optimización)

1. **Performance Optimization**
   - [ ] Batch encryption operations
   - [ ] Parallel decryption
   - [ ] Memory optimization

2. **Advanced Features**
   - [ ] Threshold decryption
   - [ ] Proxy re-encryption
   - [ ] Security hardening

---

## CONCLUSIONES FASE 2

### Logros
- ✅ Módulo FHEConsensus implementado
- ✅ Votos encriptados funcionales
- ✅ Broadcast de votos encriptados
- ✅ Integración base con gossipsub

### Pendientes
- 📋 Integración completa con event_loop
- 📋 Quorum verification con FHE
- 📋 Tests de integración
- 📋 Benchmarks de performance

### Siguientes Pasos
1. Integrar FHEConsensus en event_loop
2. Implementar quorum verification
3. Ejecutar tests de integración
4. Performance benchmarks

---

**Documento:** FASE2_INTEGRATION.md  
**Fecha:** 16 de diciembre de 2026  
**Estado:** En Implementación
