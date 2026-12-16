# AJUSTE DE PLAN - eBPF Blockchain PoC de Red

**Fecha:** 16 de diciembre de 2026  
**Versión:** 1.0  
**Estado:** Plan Ajustado para Propósito Real

---

## RESUMEN DEL AJUSTE

### Hallazgo Crítico

El proyecto **eBPF Blockchain** es un **laboratorio experimental para simular una red blockchain P2P**, con foco en:

1. **Red P2P** (libp2p, gossipsub, DHT)
2. **Sistemas criptográficos** (Ed25519, FHE/RLWE)
3. **Sistemas de consenso** (PoS, quorum 2/3)

**NO es un blockchain para usuarios** - la capa de API REST y UI NO es el propósito principal.

### Impacto en Plan FHE/RLWE

El plan original de FHE/RLWE se ajustó para enfocarse en **investigación criptográfica en la red**, NO como feature para usuarios:

```
Objetivo original: Encriptar transacciones para privacidad de usuarios
Objetivo ajustado: Encriptar mensajes P2P para investigación de privacidad en consenso
```

---

## CAMBIOS APLICADOS

### 1. Foco Cambiado: API REST → P2P Network

| Original | Ajustado |
|----------|----------|
| API REST para usuarios | P2P networking con FHE |
| Blockchain explorer | Research metrics en Grafana |
| Transaction privacy | Message privacy en gossipsub |
| User wallets | Validator anonymity en consensus |

### 2. Parámetros FHE Ajustados

| Original | Ajustado para PoC |
|----------|-------------------|
| degree: 2048 | degree: 1024 |
| q: 2^60 | q: 2^50 |
| Security: 128 bits | Security: 80 bits |
| Performance: <50ms | Performance: <10ms |
| Overhead: 10x | Overhead: 2-5x |

### 3. Roadmap Reducido

| Original | Ajustado |
|----------|----------|
| 24 semanas | 12 semanas (PoC) |
| Phase 4: Production | Eliminado |
| Phase 5: Evolution | Eliminado |
| API con FHE | P2P con FHE |
| Block explorer | Research dashboard |

### 4. Criterios de Aceptación Actualizados

| Original | Ajustado |
|----------|----------|
| Throughput >10 tx/seg | Throughput >10 msg/seg |
| Overhead transacción <10x | Overhead P2P <2x |
| Smart contracts con FHE | Anonymity en votos |
| DeFi con privacidad | Privacy en gossipsub |
| Production deployment | Research PoC |

---

## PLAN ACTUALIZADO

### Phase 0: PREPARACIÓN (Semanas -2 a 0)
- Investigación librerías FHE (palisade, seal)
- Definición parámetros RLWE (degree: 1024, q: 2^50)
- Setup ambiente de desarrollo

### Phase 1: FHE CORE (Semanas 1-4)
- Motor FHE base (encrypt/decrypt)
- Tipos encriptados P2P (EncryptedP2PMessage, EncryptedVote)
- Operaciones homomórficas (add, multiply)
- Key management

### Phase 2: INTEGRACIÓN P2P (Semanas 5-8)
- Gossipsub con FHE (privacidad de mensajes)
- Consensus con votos FHE (anonimato de validators)
- Tests de integración P2P
- Benchmarks de performance

### Phase 3: OPTIMIZACIÓN (Semanas 9-12)
- Performance optimization
- Advanced features (threshold decryption)
- Security hardening
- Documentation de investigación

---

## MAPA DE ARCHIVOS ACTUALIZADO

```
ebpf-node/src/
├── crypto/              # Módulo FHE (research P2P)
│   ├── mod.rs
│   ├── fhe.rs          # Motor FHE
│   ├── keygen.rs       # Key generation
│   ├── encrypt.rs      # Encriptación
│   ├── decrypt.rs      # Desencriptación
│   ├── homomorphic.rs  # Operations homomórficas
│   └── types.rs        # Tipos encriptados P2P
├── api/
│   ├── health.rs       # Health check (observabilidad)
│   └── metrics.rs      # Prometheus metrics
├── config/
│   ├── cli.rs          # Configuración de red
│   └── node.rs         # Tipos de datos de red
├── security/           # Existing - Integrar FHE
│   ├── replay.rs
│   ├── sybil.rs
│   └── eclipse.rs
├── p2p/
│   ├── swarm.rs        # P2P network
│   ├── gossip.rs       # NUEVO - Gossipsub con FHE
│   └── event_loop.rs   # Consensus con FHE
└── main.rs             # Configuración FHE
```

---

## DOCUMENTACIÓN GENERADA

| Archivo | Descripción | Actualización |
|---------|-------------|---------------|
| `ANALISIS_FHE_RLWE.md` | Análisis técnico FHE/RLWE | ✅ Versión 1.1 ajustada |
| `Future-Roadmap.md` | Roadmap actualizado | ✅ 12 semanas PoC |
| `AJUSTE_DE_PLAN.md` | Este documento | ✅ Nuevo |

---

## VERIFICACIÓN DE CONSISTENCIA

### Propósito del Proyecto
| Criterio | Estado |
|----------|--------|
| Laboratorio experimental | ✅ |
| Simulación red P2P | ✅ |
| Foco en sistemas criptográficos | ✅ |
| Foco en consenso | ✅ |
| NO interfaz con usuarios | ✅ |
| NO blockchain para transacciones reales | ✅ |

### Plan FHE Ajustado
| Criterio | Estado |
|----------|--------|
| FHE para investigación P2P | ✅ |
| Parámetros optimizados (degree: 1024) | ✅ |
| Performance ajustada (overhead: 2-5x) | ✅ |
| Roadmap reducido (12 semanas) | ✅ |
| Criterios de investigación | ✅ |

---

## PRÓXIMOS PASOS

1. **Revisar** [`ANALISIS_FHE_RLWE.md`](ANALISIS_FHE_RLWE.md) (versión 1.1 ajustada)
2. **Confirmar** que el plan de 12 semanas es realista para el propósito de PoC
3. **Ajustar** prioridades según recursos disponibles
4. **Documentar** cualquier otro cambio necesario

---

## CONCLUSIONES

El plan de implementación FHE/RLWE ha sido ajustado para ser consistente con el propósito real del proyecto:

- **Enfoque:** Investigación criptográfica en red P2P
- **No es:** Feature de privacidad para usuarios
- **Resultado:** Plan más realista, menor scope, enfoque en networking

**Plan verificado como consistente con propósito del proyecto.**

---

**Documento generado:** 16 de diciembre de 2026  
**Contacto:** Equipo de Desarrollo eBPF Blockchain
