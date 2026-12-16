# PLAN DE IMPLEMENTACIÓN - FHE Real + OpenTelemetry Observability

**Fecha:** 16 de diciembre de 2026  
**Versión:** 1.0  
**Estado:** 📋 PLAN PROPUESTO

---

## 🎯 OBJETIVO GENERAL

Transformar el sistema FHE/RLWE PoC (con implementación mock) a una implementación production-ready con:
1. **Librerías FHE reales** basadas en RLWE para producción
2. **Sistema de observabilidad completo** con OpenTelemetry + OpenObserve
3. **Capacidad de detección y diagnóstico** de errores en tiempo real

---

## 📊 ANÁLISIS DEL ESTADO ACTUAL

### FHE/RLWE Actual
| Aspecto | Estado | Problema |
|---------|--------|----------|
| Implementación | ⚠️ MOCK | Simulación con XOR, no RLWE real |
| Key Generation | ⚠️ MOCK | Generación aleatoria, no clave criptográfica |
| Encryption | ⚠️ MOCK | Simulación byte-by-byte |
| Decryption | ⚠️ MOCK | Simulación inversa |
| Homomorphic Ops | ⚠️ MOCK | Operaciones aritméticas simples |
| Seguridad | ❌ NULA | Sin propiedades criptográficas reales |
| Tests | ✅ 50+ | Cubren estructura, no funcionalidad FHE real |

### Observabilidad Actual
| Aspecto | Estado | Problema |
|---------|--------|----------|
| Metrics | ✅ Prometheus | 100+ metrics registradas |
| Logs | ✅ JSON structured | Logging con tracing-subscriber |
| Traces | ❌ FALTA | OpenTelemetry no implementado en application |
| Tempo | ✅ Configurado | OTLP receivers en :4317/:4318 |
| OpenObserve | ❌ FALTA | No configurado en stack |
| End-to-end traces | ❌ FALTA | No se trazan operaciones FHE/P2P |

---

## 🏗️ LIBRERÍAS FHE RECOMENDADAS PARA RUST

### Opción 1: **Palisade** ⭐ RECOMENDADO
```toml
palisade = "0.14"
```

**Ventajas:**
- ✅ Implementación RLWE production-ready en Rust puro
- ✅ Soporta CKKS (homomorphic encryption for numerical data)
- ✅ NTRUEncrypt, BFV, BGV criptos
- ✅ Bien mantenida, comunidad activa
- ✅ Parámetros configurables (degree, modulus)
- ✅ Integrable con nuestra arquitectura actual

**Desventajas:**
- ❌ Overhead de performance (esperado en FHE)
- ❌ Requiere mayor consumo de memoria

### Opción 2: **Concrete** (FHE en WebAssembly)
```toml
concrete = "0.1"
```

**Ventajas:**
- ✅ Optimizado para rendimiento
- ✅ API moderna y ergonomica

**Desventajas:**
- ❌ Menos maduro que Palisade
- ❌ Menos documentación

### Opción 3: **Microsoft SEAL** (bindings de Rust)
```toml
seal = "0.9"
```

**Ventajas:**
- ✅ Librería C++ de referencia de Microsoft
- ✅ Máxima seguridad y performance

**Desventajas:**
- ❌ Dependencia de C++/bindings
- ❌ Más complejo de integrar

---

## 📊 PLAN DE IMPLEMENTACIÓN

### PHASE 1: Migración FHE a Palisade (Semanas 1-3)

#### Tópico 1.1: Setup e Investigación (Días 1-3)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Investigación API Palisade | 1 día | Documento con ejemplos de uso |
| Setup cargo dependencies | 0.5 días | Cargo.toml con palisade 0.14 |
| Tests de concepto (PoC) | 1.5 días | Encrypt/decrypt funcional con datos reales |

**Criterios de Aceptación:**
- ✅ Palisade compilado sin warnings
- ✅ Ejemplo básico encrypt/decrypt funciona
- ✅ Documentación de API creada

#### Tópico 1.2: Adaptación de Parámetros (Días 4-7)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Mapear parámetros PoC → Palisade | 1 día | Table de mapeo degree=1024 → Palisade |
| Configurar key generation | 1 día | KeyGen con parámetros RLWE reales |
| Implementar homomorphic ops | 2 días | Add/Mul con cifrados reales |

**Criterios de Aceptación:**
- ✅ degree=1024 configurado en Palisade
- ✅ security=80 bits mantenido
- ✅ q=2^50 → Palisade modulus configuration
- ✅ Homomorphic addition funciona
- ✅ Homomorphic multiplication funciona

#### Tópico 1.3: Integración con Tipos Existentes (Días 8-14)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Adaptar FheEncryptor | 2 días | Encryptor usando Palisade |
| Adaptar FheDecryptor | 2 días | Decryptor usando Palisade |
| Adaptar types.rs | 1 día | EncryptedString compatible con Palisade |
| Tests unitarios actualizados | 2 días | Tests pasan con Palisade |

**Criterios de Aceptación:**
- ✅ FheEncryptor encrypt_p2p_message compila
- ✅ FheDecryptor decrypt_p2p_message compila
- ✅ EncryptedVote serializable con Palisade
- ✅ 50+ tests pasan (o actualizados)
- ✅ No breaking changes en API pública

#### Tópico 1.4: Performance Testing (Días 15-21)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Benchmarks individuales | 2 días | Times medidos para encrypt/decrypt |
| Benchmarks batch | 1 día | Times medidos para batch ops |
| Memory profiling | 1 día | Memory usage documentado |
| Optimization strategies | 2 días | Plan de optimización documentado |

**Criterios de Aceptación:**
- ✅ Benchmarking framework implementado
- ✅ Times reales documentados
- ✅ Memory footprint < 500MB por operación
- ✅ Batch operations >= 2x faster que single

### PHASE 2: OpenTelemetry Tracing (Semanas 2-4)

#### Tópico 2.1: Setup OpenTelemetry (Días 1-3)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Add OTel dependencies | 0.5 días | Cargo.toml con opentelemetry* |
| Configurar TraceProvider | 1 día | Tracer initialized at app startup |
| Configure export to Tempo | 1 día | OTLP endpoint configured |
| Health check | 0.5 días | /health endpoint incluye tracing status |

**Criterios de Aceptación:**
- ✅ opentelemetry v0.23+ installed
- ✅ opentelemetry_sdk installed
- ✅ opentelemetry-otlp installed
- ✅ Tempo endpoint reachable
- ✅ Test trace sent successfully

#### Tópico 2.2: Instrumentation Core (Días 4-10)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Instrument crypto module | 2 días | FHE ops traced with proper spans |
| Instrument P2P module | 2 días | Gossip messages traced |
| Instrument consensus | 2 días | Vote flow traced end-to-end |
| Instrument API handlers | 1 día | HTTP requests traced |

**Criterios de Aceptación:**
- ✅ FHE encrypt/decrypt spans created
- ✅ Span duration measured
- ✅ Span attributes: tx_id, voter_id, operation_type
- ✅ P2P message publish/subscribe traced
- ✅ Vote broadcast flow traced
- ✅ API endpoints traced with latency

#### Tópico 2.3: Error Detection & Diagnostics (Días 11-17)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Error span tagging | 1 día | Errors tagged with exception.type |
| Context propagation | 1 día | Context passed across modules |
| Custom events | 1 día | Custom events for FHE key rotation |
| Distributed tracing | 2 días | Traces across multiple nodes |
| Alerting rules | 1 día | Alerts for long spans/errors |

**Criterios de Aceptación:**
- ✅ Errors captured in spans
- ✅ Exception attributes populated
- ✅ Context propagated through async calls
- ✅ Custom events logged (key rotation, etc.)
- ✅ Distributed traces visible in Tempo

#### Tópico 2.4: Integration Testing (Días 18-21)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Test single node tracing | 1 día | Trace visible in Tempo |
| Test multi-node tracing | 2 días | Distributed trace across 3 nodes |
| Test error detection | 1 día | Error triggers trace capture |
| Test performance impact | 1 día | < 5% overhead from tracing |

**Criterios de Aceptación:**
- ✅ Single node: all operations traced
- ✅ Multi-node: parent-child spans across nodes
- ✅ Errors properly captured
- ✅ Performance overhead < 5%

### PHASE 3: OpenObserve Integration (Semana 5)

#### Tópico 3.1: OpenObserve Setup (Días 1-3)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Deploy OpenObserve container | 1 día | docker-compose with openobserve |
| Configure ingestion | 1 día | OTLP + syslog receivers configured |
| Create stream schemas | 1 día | Streams: ebpf_metrics, ebpf_traces, ebpf_logs |

**Criterios de Aceptación:**
- ✅ OpenObserve container running
- ✅ Web UI accessible on :5080
- ✅ OTLP receiver on :5081
- ✅ Syslog receiver on :5514
- ✅ Streams created (metrics, traces, logs)

#### Tópico 3.2: Data Export (Días 4-7)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Export metrics to OpenObserve | 1 día | Prometheus metrics exported |
| Export traces to OpenObserve | 1 día | Tempo traces forwarded |
| Export logs to OpenObserve | 1 día | Structured logs forwarded |
| Dashboard creation | 2 días | Dashboards created for FHE/P2P |

**Criterios de Aceptación:**
- ✅ Metrics available in OpenObserve
- ✅ Traces available in OpenObserve
- ✅ Logs available in OpenObserve
- ✅ FHE-specific dashboard created
- ✅ P2P monitoring dashboard created

#### Tópico 3.3: Advanced Features (Días 8-10)
| Tarea | Duración | Criterio de Aceptación |
|-------|----------|------------------------|
| Alert rules | 1 día | Alerts configured for anomalies |
| Retention policies | 1 día | Retention configured per stream |
| Search queries | 1 día | Query examples documented |
| Integration with Grafana | 2 días | Grafana + OpenObserve datasource |

**Criterios de Aceptación:**
- ✅ Alerts configured for key events
- ✅ Retention: metrics=30d, traces=7d, logs=14d
- ✅ Search queries documented
- ✅ Grafana dashboard with OpenObserve datasource

---

## 📋 CRITERIOS DE ACEPTACIÓN GLOBALES

### FHE Implementation
| ID | Criterio | Estado |
|----|----------|--------|
| FHE-R001 | Implementación RLWE real (no mock) | 📋 Pendiente |
| FHE-R002 | Key generation criptográficamente segura | 📋 Pendiente |
| FHE-R003 | Encryption con propiedades homomórficas reales | 📋 Pendiente |
| FHE-R004 | Security ≥ 80 bits mantenido | 📋 Pendiente |
| FHE-R005 | Performance aceptable para PoC | 📋 Pendiente |
| FHE-R006 | Tests actualizados y passing | 📋 Pendiente |

### OpenTelemetry
| ID | Criterio | Estado |
|----|----------|--------|
| OT-L001 | OpenTelemetry SDK integrado | 📋 Pendiente |
| OT-L002 | Traces exportados a Tempo | 📋 Pendiente |
| OT-L003 | Distributed tracing multi-node | 📋 Pendiente |
| OT-L004 | Performance overhead < 5% | 📋 Pendiente |
| OT-L005 | Error capture automático | 📋 Pendiente |

### OpenObserve
| ID | Criterio | Estado |
|----|----------|--------|
| OO-L001 | OpenObserve desplegado | 📋 Pendiente |
| OO-L002 | Ingestión de metrics/traces/logs | 📋 Pendiente |
| OO-L003 | Dashboards creados | 📋 Pendiente |
| OO-L004 | Alertas configuradas | 📋 Pendiente |
| OO-L005 | Integración con Grafana | 📋 Pendiente |

---

## 🔄 MIGRACIÓN BACKWARDS COMPATIBLE

### Strategy: Feature Toggle + Dual Mode

```rust
// FHE_CONFIG.toml
[feature_flags]
use_real_fhe = false  # true for production

[fhe.mock]
enabled = true
degree = 1024

[fhe.real]
enabled = false
crypto = "palisade"
degree = 1024
modulus_bits = 50
```

### Implementation Pattern

```rust
pub enum FheEngineType {
    Mock,
    Real(PalisadeEngine),
}

impl FheEngineType {
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<Vec<u8>, FheError> {
        match self {
            FheEngineType::Mock => mock_encrypt(plaintext),
            FheEngineType::Real(engine) => engine.encrypt(plaintext),
        }
    }
    
    pub fn decrypt(&self, ciphertext: &[u8]) -> Result<Vec<u8>, FheError> {
        match self {
            FheEngineType::Mock => mock_decrypt(ciphertext),
            FheEngineType::Real(engine) => engine.decrypt(ciphertext),
        }
    }
}
```

### Migration Plan
1. **Week 1-3**: Implement Real FHE alongside Mock (dual mode)
2. **Week 4**: Feature flag toggle for testing
3. **Week 5**: Default to Real FHE in production
4. **Week 6**: Remove Mock FHE code

---

## 🧪 TESTING STRATEGY

### FHE Real Testing
```bash
# Unit tests with Palisade
cargo test --package ebpf-node crypto::fhe --features fhe-real

# Integration tests
cargo test --package ebpf-node p2p::fhe_consensus --features fhe-real

# Performance benchmarks
cargo bench --package ebpf-node --features fhe-real
```

### OpenTelemetry Testing
```bash
# Test tracing
cargo test --package ebpf-node tracing --features tracing

# Test distributed traces
./scripts/test_distributed_tracing.sh

# Test error capture
cargo test --package ebpf-node error_capture --features error-capture
```

---

## 📊 METRICS GLOBALES DEL PLAN

| Fase | Duración | Archivos | Líneas | Tests |
|------|----------|----------|--------|-------|
| Phase 1: FHE Real | 3 semanas | ~15 | ~2,000 | ~20 |
| Phase 2: OTel | 3 semanas | ~10 | ~1,500 | ~15 |
| Phase 3: OpenObserve | 2 semanas | ~5 | ~800 | ~10 |
| **Total** | **8 semanas** | **~30** | **~4,300** | **~45** |

---

## 🚀 DEPLOYMENT CHECKLIST

### Pre-deployment
- [ ] Todos los tests pasan (cargo test)
- [ ] Benchmarks ejecutados y documentados
- [ ] Documentation actualizada
- [ ] Security audit completado
- [ ] Performance baseline documentado

### Deployment
- [ ] Feature flags configurados
- [ ] Rollback plan documentado
- [ ] Monitoring dashboards activos
- [ ] Alert rules configuradas
- [ ] Runbook de incidentes disponible

### Post-deployment
- [ ] Monitoreo de métricas en tiempo real
- [ ] Alertas de error activas
- [ ] Performance tracking activado
- [ ] User feedback collection

---

## 📞 RECURSOS Y REFERENCIAS

### Librerías FHE
- [Palisade Documentation](https://docs.rs/palisade/)
- [CKKS Scheme](https://microsoft.github.io/SEAL/ckks/)
- [RLWE Basics](https://www.cis.upenn.edu/~cpinter/teaching/cise621-2020-401/RLWE.pdf)

### OpenTelemetry
- [OpenTelemetry Rust](https://opentelemetry.io/docs/instrumentation/rust/)
- [OTLP Protocol](https://github.com/open-telemetry/opentelemetry-proto/)
- [Tempo Integration](https://grafana.com/docs/tempo/latest/setup/setup-options/)

### OpenObserve
- [OpenObserve Docs](https://openobserve.ai/docs/)
- [OTLP Receiver](https://openobserve.ai/docs/otlp/)
- [Integration Examples](https://openobserve.ai/docs/integrations/)

---

## ⚠️ RIESGOS Y MITIGACIONES

### Riesgos Técnicos
| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Performance degradation | Alta | Medio | Caching, batch ops |
| Memory usage increase | Media | Alto | Tuning de parámetros |
| Breaking API changes | Baja | Alto | Feature flags, gradual rollout |
| Complexity increase | Media | Medio | Comprehensive tests |

### Riesgos de Implementación
| Riesgo | Probabilidad | Impacto | Mitigación |
|--------|--------------|---------|------------|
| Timeline delay | Media | Medio | Sprints cortos, MVP first |
| Integration issues | Media | Medio | Early integration testing |
| Team learning curve | Alta | Bajo | Documentation, training |

---

**Próximo Paso:** Aprobación del plan y commencement de Phase 1

**Estado:** 📋 **PLAN PROPUESTO - PENDIENTE DE APROBACIÓN**

---

Generated: 16 de diciembre de 2026  
Version: 1.0  
Status: PROPOSED
