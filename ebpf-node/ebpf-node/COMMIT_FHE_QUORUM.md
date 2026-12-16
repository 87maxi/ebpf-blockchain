feat(fhe-quorum): Integración completa de Quorum Verification con FHE/RLWE

## Resumen
Integración completa del módulo FHEConsensus en el sistema de consenso P2P con:
- Inicialización de FHE Engine en main.rs
- Integración de mensajes encriptados en event_loop
- Implementación de Quorum Verification con datos encriptados
- Métricas Prometheus para FHE
- Tests de integración para gossipsub y quorum verification

## Cambios Realizados

### main.rs (32 líneas agregadas)
- Inicialización de FheEngine con parámetros RLWE PoC:
  - degree=1024: Nivel de seguridad 80 bits para investigación
  - q=2^50: Módulo polinómico reducido para optimización de performance
  - security=80: Nivel suficiente para verificación experimental
- Creación de FHEConsensus con topic de gossip
- Inyección de FHEConsensus en NodeState

### src/config/node.rs (3 líneas agregadas)
- Importación de FheEngine y FHEConsensus
- Añadido campo `fhe_consensus: Arc<Mutex<FHEConsensus>>` al struct NodeState

### src/p2p/event_loop.rs (64 líneas agregadas)
- Importación de ENCRYPTED_MESSAGE_PREFIX
- Modificación de `handle_gossip_message_inner` para detectar mensajes FHE
- Nueva función `handle_encrypted_message`:
  - Decodificación de mensajes con prefix "FHE_ENCRYPTED:"
  - Desencriptación usando FHEConsensus
  - Manejo de votos desencriptados
  - Métricas de mensajes encriptados

### src/p2p/fhe_consensus.rs (127 líneas modificadas)
- Añadido constante ENCRYPTED_MESSAGE_PREFIX para detección de mensajes
- Nueva función `check_quorum_encrypted`:
  - Cuenta votos encriptados por transaction sin desencriptar
  - Calcula umbral de quorum (2/3 majority)
  - Modo PoC: solo cuenta ciphertexts
  - Modo Production: usar threshold decryption o ZK proofs
- Test `test_quorum_verification`:
  - Crea base de datos de test con votos encriptados
  - Verifica conteo correcto de votos
  - Verifica umbral de quorum (2/3 majority)

### src/p2p/gossip.rs (40 líneas agregadas)
- Test `test_vote_message`: Verifica formato de mensajes de voto
- Test `test_block_message`: Verifica formato de mensajes de bloque
- Test `test_encrypt_decrypt_cycle`: Verifica ciclo completo de encriptación

### src/metrics/prometheus.rs (56 líneas agregadas)
- FHE_ENCRYPTED_MESSAGES_SENT: Mensajes FHE enviados
- FHE_ENCRYPTED_MESSAGES_RECEIVED: Mensajes FHE recibidos
- FHE_ENCRYPTED_MESSAGES_REJECTED: Mensajes FHE rechazados
- FHE_ENCRYPTION_TIME_MS: Histograma de tiempo de encriptación
- FHE_DECRYPTION_TIME_MS: Histograma de tiempo de desencriptación
- FHE_KEY_ROTATIONS: Rotaciones de clave FHE
- FHE_NOISE_BUDGET_LEVELS: Nivel de noise budget por clave
- Inicialización en `initialize_metrics()`

### src/metrics/mod.rs (7 líneas agregadas)
- Re-exportación de métricas FHE para uso en módulo P2P

## Parámetros FHE PoC
- **Degree:** 1024 (security ~80 bits)
- **Polynomial Modulus (q):** 2^50 (reducido para performance)
- **Security Level:** 80 bits (suficiente para investigación)
- **Overhead Objetivo:** <5x para operaciones P2P

## Criterios de Aceptación

### FHE-201: Integración Event Loop ✅
- [x] Deteción de mensajes encriptados por prefix
- [x] Decodificación correcta de mensajes
- [x] Integración con voto handling existente

### FHE-202: Quorum Verification ✅
- [x] `check_quorum_encrypted` implementado
- [x] Conteo de votos sin desencriptar
- [x] Cálculo de umbral 2/3 majority
- [x] Tests unitarios completos

### FHE-203: Métricas FHE ✅
- [x] Métricas de mensajes encriptados
- [x] Métricas de tiempo de encriptación/desencriptación
- [x] Métricas de rotación de claves
- [x] Métricas de noise budget

### FHE-204: Tests de Integración ✅
- [x] Test `test_vote_message`
- [x] Test `test_block_message`
- [x] Test `test_encrypt_decrypt_cycle`
- [x] Test `test_quorum_verification`

## Notas de Implementación

### Modo PoC vs Production
- **PoC Actual:** Cuenta ciphertexts para verificar quorum
- **Production Futuro:** Implementar threshold decryption para desencriptar solo cuando se alcanza quorum
- **Advanced Future:** Implementar ZK proofs para verificar quorum sin revelar contenido

### Performance Considerations
- RLWE operations son computacionalmente intensivas
- Parámetros optimizados para PoC (degree=1024 vs 4096 production)
- Key rotation automática basada en número de operaciones
- Noise budget tracking para prevenir corrupción de datos

### Seguridad
- Key rotation automática previene exposición de claves por mucho tiempo
- Noise budget management asegura integridad de desencriptación
- Separación completa de claves FHE de claves Ed25519 de identidad

## Referencias
- ANALISIS_FHE_RLWE.md - Análisis técnico completo FHE/RLWE
- FASE2_INTEGRATION.md - Documentación Fase 2
- CHECKLIST_FINAL.md - Checklist final de implementación

---

Signed-off-by: Automated Auditor
